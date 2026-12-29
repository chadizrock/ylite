use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring};
use jni::JNIEnv;

const AD_HOSTS: &[&str] = &["doubleclick.net", "googlesyndication.com",
    "googleadservices.com", "adservice.google.com"];
const AD_PATHS: &[&str] = &["/pagead/", "/api/stats/ads", "/ptracking", "/get_midroll_"];

pub fn is_ad(url: &str) -> bool {
    let rest = url.split_once("://").map_or(url, |x| x.1);
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(end);
    let path = tail.split(['?', '#']).next().unwrap_or("");
    let under = |d: &str| host == d || host.ends_with(&format!(".{d}"));
    AD_HOSTS.iter().any(|d| under(d))
        || (under("youtube.com") && AD_PATHS.iter().any(|p| path.starts_with(p)))
}

#[no_mangle]
pub extern "system" fn Java_com_ytlite_app_Native_shouldBlock(
    mut env: JNIEnv, _: JClass, url: JString) -> jboolean {
    env.get_string(&url).map(|s| is_ad(&String::from(s)) as jboolean).unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_ytlite_app_Native_script(env: JNIEnv, _: JClass) -> jstring {
    env.new_string(include_str!("clean.js"))
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::is_ad;
    #[test]
    fn filters() {
        assert!(is_ad("https://ad.doubleclick.net/x"));
        assert!(is_ad("https://m.youtube.com/pagead/viewthroughconversion"));
        assert!(!is_ad("https://m.youtube.com/watch?v=abc"));
        assert!(!is_ad("https://m.youtube.com/api/stats/watchtime"));
        assert!(!is_ad("https://notdoubleclick.net/"));
    }
}
