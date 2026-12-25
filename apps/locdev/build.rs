//! Windows: links the Visual C++ runtime into the program. A clean install
//! doesn't have `VCRUNTIME140.dll`, and without it nothing here would start.

fn main() {
    static_vcruntime::metabuild();
}
