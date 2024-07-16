use macros::{AutoDebug, AutoDeref};


#[derive(Debug, AutoDeref)]
#[deref(mutable = true, field = "inner")]
struct RespBulkString {
    inner: String,
    nothing: (),
}

fn main() {

}