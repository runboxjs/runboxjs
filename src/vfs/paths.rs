pub(super) fn segments(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|part| !part.is_empty())
}

pub(super) fn canonical(path: &str) -> std::borrow::Cow<'_, str> {
    if path == "/" || (path.starts_with('/') && !path.ends_with('/') && !path.contains("//")) {
        return path.into();
    }
    let mut key = String::with_capacity(path.len() + 1);
    for part in segments(path) {
        key.push('/');
        key.push_str(part);
    }
    if key.is_empty() {
        key.push('/');
    }
    key.into()
}
