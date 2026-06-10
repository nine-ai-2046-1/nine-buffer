## 1. CLI Updates

- [x] 1.1 Change `--image` from `String` to `Vec<String>` in `PostArgs`
- [x] 1.2 Make `--image` optional (remove required constraint)
- [x] 1.3 Update help text for `--image` to indicate it can be repeated

## 2. API Client Updates

- [x] 2.1 Change `create_post()` parameter from `image_url: &str` to `image_urls: &[String]`
- [x] 2.2 Build assets array only when image_urls is non-empty
- [x] 2.3 Omit `assets` field entirely for text-only posts

## 3. Main Integration

- [x] 3.1 Update main.rs to pass image URLs vector to API function
- [x] 3.2 Handle empty image vec case

## 4. Testing

- [x] 4.1 Test text-only post (no --image flag)
- [x] 4.2 Test single image post (--image once)
- [x] 4.3 Test multiple image post (--image twice)
- [x] 4.4 Verify help output shows correct usage
