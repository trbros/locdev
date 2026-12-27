// @locdev/storage 0.1.0, https://locdev.app/docs/storage

// Package storage keeps files in S3-compatible storage: LocDev's own server
// while you develop, and Amazon S3, Cloudflare R2 or another service in
// production. The code is the same; only the environment changes:
//
//	AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, AWS_REGION   the account
//	AWS_BUCKET                                             where files go
//	AWS_ENDPOINT_URL_S3                                    not needed on Amazon S3
//	AWS_USE_PATH_STYLE_ENDPOINT                            "true" for R2 and others
//
// LocDev sets them for the site it runs. In production, set them at your host.
package storage

import (
	"context"
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"regexp"
	"strings"
	"time"

	"github.com/aws/aws-sdk-go-v2/aws"
	"github.com/aws/aws-sdk-go-v2/config"
	"github.com/aws/aws-sdk-go-v2/service/s3"
)

// File is what the browser says it will send.
type File struct {
	Name string `json:"name"`
	Type string `json:"type"`
	Size int64  `json:"size"`
}

// Upload is what the browser needs to send the file straight to the storage.
type Upload struct {
	Key     string            `json:"key"` // save this: it is how you find the file again
	URL     string            `json:"url"`
	Method  string            `json:"method"`
	Headers map[string]string `json:"headers"`
	View    string            `json:"view"` // shows the file right after the upload
}

// Storage is a bucket and the client that reaches it.
type Storage struct {
	Client *s3.Client
	Bucket string
	// Types accepted by CreateUpload; "image/*" is any image.
	Types []string
	// MaxBytes of one upload.
	MaxBytes int64
}

// ErrNotAllowed wraps the reasons that are safe to show.
var ErrNotAllowed = errors.New("upload not allowed")

// New reads the environment. Call it once, when the server starts.
func New(ctx context.Context) (*Storage, error) {
	bucket := os.Getenv("AWS_BUCKET")
	if bucket == "" {
		return nil, errors.New("AWS_BUCKET isn't set: choose where this site's files go in LocDev, or set it at your host")
	}
	// The SDK reads the keys, the region and the endpoint by itself.
	cfg, err := config.LoadDefaultConfig(ctx)
	if err != nil {
		return nil, err
	}
	client := s3.NewFromConfig(cfg, func(o *s3.Options) {
		o.UsePathStyle = os.Getenv("AWS_USE_PATH_STYLE_ENDPOINT") == "true"
	})
	return &Storage{
		Client:   client,
		Bucket:   bucket,
		Types:    []string{"image/*", "application/pdf"},
		MaxBytes: 10 << 20,
	}, nil
}

// IsLocal says whether files go to LocDev's own server, on this computer.
func IsLocal() bool {
	return strings.HasPrefix(os.Getenv("AWS_ENDPOINT_URL_S3"), "http://127.0.0.1:")
}

var unsafe = regexp.MustCompile(`[^A-Za-z0-9_.-]+`)

// NewKey makes a key nobody can guess, that still ends in the file's name.
func NewKey(name string) (string, error) {
	id := make([]byte, 16)
	if _, err := rand.Read(id); err != nil {
		return "", err
	}
	safe := strings.TrimLeft(unsafe.ReplaceAllString(name, "-"), "-.")
	if len(safe) > 80 {
		safe = safe[len(safe)-80:]
	}
	if safe == "" {
		safe = "file"
	}
	return "uploads/" + hex.EncodeToString(id) + "-" + safe, nil
}

func (s *Storage) accepts(kind string) bool {
	for _, t := range s.Types {
		if t == kind || strings.HasSuffix(t, "/*") && strings.HasPrefix(kind, t[:len(t)-1]) {
			return true
		}
	}
	return false
}

// CreateUpload signs a link that takes one file of this size for five
// minutes. The SDK for Go doesn't sign the type: call CheckUpload when the key
// comes back.
func (s *Storage) CreateUpload(ctx context.Context, f File) (*Upload, error) {
	if f.Name == "" || f.Size < 1 {
		return nil, fmt.Errorf("%w: send the file's name, type and size", ErrNotAllowed)
	}
	if !s.accepts(f.Type) {
		return nil, fmt.Errorf("%w: files of type %q aren't accepted", ErrNotAllowed, f.Type)
	}
	if f.Size > s.MaxBytes {
		return nil, fmt.Errorf("%w: the file is larger than %d MB", ErrNotAllowed, s.MaxBytes>>20)
	}
	key, err := NewKey(f.Name)
	if err != nil {
		return nil, err
	}
	signed, err := s3.NewPresignClient(s.Client).PresignPutObject(ctx, &s3.PutObjectInput{
		Bucket:        &s.Bucket,
		Key:           &key,
		ContentLength: aws.Int64(f.Size),
	}, s3.WithPresignExpires(5*time.Minute))
	if err != nil {
		return nil, err
	}
	view, err := s.FileURL(ctx, key, time.Hour)
	if err != nil {
		return nil, err
	}
	return &Upload{Key: key, URL: signed.URL, Method: signed.Method, Headers: map[string]string{"Content-Type": f.Type}, View: view}, nil
}

var made = regexp.MustCompile(`^uploads/[0-9a-f]{32}-[A-Za-z0-9_.-]+$`)

// CheckUpload looks at what was really sent, before you save the key with
// your data. A file outside the limits is deleted.
func (s *Storage) CheckUpload(ctx context.Context, key string) error {
	// Only keys that NewKey made: nobody picks another file to delete.
	if !made.MatchString(key) {
		return fmt.Errorf("%w: that isn't an uploaded file", ErrNotAllowed)
	}
	file, err := s.Client.HeadObject(ctx, &s3.HeadObjectInput{Bucket: &s.Bucket, Key: &key})
	if err != nil {
		return err
	}
	if aws.ToInt64(file.ContentLength) > s.MaxBytes || !s.accepts(aws.ToString(file.ContentType)) {
		if err := s.Delete(ctx, key); err != nil {
			return err
		}
		return fmt.Errorf("%w: the file sent isn't one of the accepted ones", ErrNotAllowed)
	}
	return nil
}

// FileURL is a link to a private file that stops working after a while.
func (s *Storage) FileURL(ctx context.Context, key string, expires time.Duration) (string, error) {
	signed, err := s3.NewPresignClient(s.Client).PresignGetObject(ctx, &s3.GetObjectInput{Bucket: &s.Bucket, Key: &key}, s3.WithPresignExpires(expires))
	if err != nil {
		return "", err
	}
	return signed.URL, nil
}

// Save stores a file your server already has.
func (s *Storage) Save(ctx context.Context, key, contentType string, body io.ReadSeeker) error {
	_, err := s.Client.PutObject(ctx, &s3.PutObjectInput{Bucket: &s.Bucket, Key: &key, ContentType: &contentType, Body: body})
	return err
}

// Delete removes a file.
func (s *Storage) Delete(ctx context.Context, key string) error {
	_, err := s.Client.DeleteObject(ctx, &s3.DeleteObjectInput{Bucket: &s.Bucket, Key: &key})
	return err
}

// Handler answers POST /api/uploads. allow says who may upload.
func (s *Storage) Handler(allow func(*http.Request) bool) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		answer := func(status int, value any) {
			w.Header().Set("Content-Type", "application/json")
			w.WriteHeader(status)
			_ = json.NewEncoder(w).Encode(value)
		}
		if !allow(r) {
			answer(http.StatusForbidden, map[string]string{"error": "You can't upload files."})
			return
		}
		var file File
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 64<<10)).Decode(&file); err != nil {
			answer(http.StatusBadRequest, map[string]string{"error": "Send the file's name, type and size."})
			return
		}
		upload, err := s.CreateUpload(r.Context(), file)
		switch {
		case errors.Is(err, ErrNotAllowed):
			answer(http.StatusBadRequest, map[string]string{"error": err.Error()})
		case err != nil:
			answer(http.StatusInternalServerError, map[string]string{"error": "The upload couldn't be signed."})
		default:
			answer(http.StatusOK, upload)
		}
	})
}
