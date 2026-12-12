//! The picture types the app knows, in one table: each type's MIME name, its file endings and whether its
//! first bytes tell it. Told by first bytes (`sniff`): PNG, JPEG, WebP and GIF; AVIF and SVG only by a file's
//! ending (`by_ending`), as a card's assets name them. A caller that takes fewer types filters `sniff`'s answer
//! (a chat's attachments take no GIF).

use image::ImageFormat;

/// A picture type: its MIME name, its endings (the first is the one a file of it is given), and the format
/// its first bytes show where they tell it.
struct PictureType {
    mime: &'static str,
    endings: &'static [&'static str],
    sniffed: Option<ImageFormat>,
}

const TYPES: &[PictureType] = &[
    PictureType {
        mime: "image/png",
        endings: &["png"],
        sniffed: Some(ImageFormat::Png),
    },
    PictureType {
        mime: "image/jpeg",
        endings: &["jpg", "jpeg"],
        sniffed: Some(ImageFormat::Jpeg),
    },
    PictureType {
        mime: "image/webp",
        endings: &["webp"],
        sniffed: Some(ImageFormat::WebP),
    },
    PictureType {
        mime: "image/gif",
        endings: &["gif"],
        sniffed: Some(ImageFormat::Gif),
    },
    PictureType {
        mime: "image/avif",
        endings: &["avif"],
        sniffed: None,
    },
    PictureType {
        mime: "image/svg+xml",
        endings: &["svg"],
        sniffed: None,
    },
];

/// The type of a picture by its first bytes: PNG, JPEG, WebP or GIF; none for anything else.
pub fn sniff(data: &[u8]) -> Option<&'static str> {
    let format = image::guess_format(data).ok()?;
    TYPES
        .iter()
        .find(|known| known.sniffed == Some(format))
        .map(|known| known.mime)
}

/// The ending a file of the picture type `mime` is given; none for a type not in the table.
pub fn ending(mime: &str) -> Option<&'static str> {
    TYPES
        .iter()
        .find(|known| known.mime == mime)
        .map(|known| known.endings[0])
}

/// The picture type of a file ending (`png`, `JPG`; without the dot, any case); none for another.
pub fn by_ending(ending: &str) -> Option<&'static str> {
    TYPES
        .iter()
        .find(|known| known.endings.iter().any(|e| e.eq_ignore_ascii_case(ending)))
        .map(|known| known.mime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniff_tells_the_four_types_by_their_first_bytes() {
        let webp = b"RIFF\0\0\0\0WEBPVP8 ";
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(sniff(b"\xff\xd8\xff\xe0...."), Some("image/jpeg"));
        assert_eq!(sniff(webp), Some("image/webp"));
        assert_eq!(sniff(b"GIF87a...."), Some("image/gif"));
        assert_eq!(sniff(b"GIF89a...."), Some("image/gif"));
        assert_eq!(sniff(b"BM......"), None, "a BMP is none of them");
        // As the hand-written sniff of expression packs had it: PNG's whole 8-byte signature, WebP's RIFF
        // with WEBP at byte 8.
        assert_eq!(sniff(b"\x89PNG...."), None);
        assert_eq!(sniff(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(
            sniff(b"\0\0\0\x1cftypavif"),
            None,
            "an AVIF is told by its ending only"
        );
        assert_eq!(sniff(b"<svg"), None);
    }

    #[test]
    fn endings_and_types_answer_each_other() {
        assert_eq!(ending("image/jpeg"), Some("jpg"));
        assert_eq!(ending("image/webp"), Some("webp"));
        assert_eq!(ending("text/plain"), None);
        assert_eq!(by_ending("JPEG"), Some("image/jpeg"));
        assert_eq!(by_ending("svg"), Some("image/svg+xml"));
        assert_eq!(by_ending("mp3"), None);
        for known in TYPES {
            assert_eq!(by_ending(ending(known.mime).unwrap()), Some(known.mime));
        }
    }
}
