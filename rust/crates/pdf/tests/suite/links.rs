//! Where links lead (Swift: PDFLinkPeekTests.swift).

use crate::support::open;
use model::pdf::{PageLinkTarget, Point};
use pdf::PdfFile;
use std::fmt::Write;

/// Three pages of letter size with one link on the first. `keys` belong to the second one. The pages are the
/// objects 3, 4 and 5.
fn linked(link: &str, keys: &str) -> PdfFile {
    let page = |keys: &str| format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]{keys}>>");
    let objects = [
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        "<</Type/Pages/Kids[3 0 R 4 0 R 5 0 R]/Count 3>>".to_owned(),
        page("/Annots[6 0 R]"),
        page(keys),
        page(""),
        format!("<</Type/Annot/Subtype/Link/Rect[200 600 300 620]{link}>>"),
    ];
    let mut text = "%PDF-1.4\n".to_owned();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (index, object) in objects.iter().enumerate() {
        writeln!(table, "{:010} 00000 n ", text.len()).unwrap();
        writeln!(text, "{} 0 obj\n{object}\nendobj", index + 1).unwrap();
    }
    let start = text.len();
    write!(text, "{table}trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF\n", objects.len() + 1).unwrap();
    open(text.into_bytes())
}

fn target(link: &str, keys: &str) -> Option<PageLinkTarget> {
    linked(link, keys).links().unwrap().pop().map(|link| link.target)
}

fn spot(link: &str, keys: &str) -> (f64, f64) {
    match target(link, keys) {
        Some(PageLinkTarget::Page { page: 1, spot: Point { x, y } }) => (x.round(), y.round()),
        other => panic!("{link} leads to {other:?}"),
    }
}

/// Swift: testFindsLinksWithAnActionOrADestinationAndNoOthers
#[test]
fn links_into_the_file_have_an_action_or_a_destination() {
    for link in ["/Dest[4 0 R/XYZ 50 120 0]", "/A<</S/GoTo/D[4 0 R/XYZ 50 120 0]>>"] {
        assert_eq!(spot(link, ""), (50.0, 672.0), "{link}");
    }
    let elsewhere = [
        "/A<</S/URI/URI(two.pdf)>>",
        "/A<</S/Launch/F(two.pdf)>>",
        "/A<</S/GoToR/F(two.pdf)/D[2/Fit]>>",
        "/A<</S/GoToR/F(two.pdf)/D[4 0 R/Fit]>>",
        "/A<</S/Named/N/NextPage>>",
        // A named place, an object and a page number that the document does not have.
        "/A<</S/GoTo/D/missing>>",
        "/Dest[99 0 R/XYZ 50 120 0]",
        "/Dest[40/XYZ 50 120 0]",
    ];
    for link in elsewhere {
        assert_eq!(target(link, ""), None, "{link}");
    }
    for link in ["/A<</S/URI/URI(https://a.b)>>", "/A<</S/URI/URI(https://a.b)>>/Dest[4 0 R/XYZ 50 120 0]"] {
        assert_eq!(target(link, ""), Some(PageLinkTarget::Url("https://a.b".into())), "{link}");
    }
}

/// Swift: testPlaceFollowsRotationAndCropping
#[test]
fn the_place_follows_how_the_page_is_turned_and_cropped() {
    // The crop box is 300 by 500 points and starts at (100, 200). The target is 30 points from its left edge
    // and 40 from its top.
    let places = [(0, (30.0, 40.0)), (90, (460.0, 30.0)), (180, (270.0, 460.0)), (270, (40.0, 270.0))];
    for (turn, expected) in places {
        let keys = format!("/CropBox[100 200 400 700]/Rotate {turn}");
        assert_eq!(spot("/Dest[4 0 R/XYZ 130 660 0]", &keys), expected, "{turn}");
    }
}

/// Swift: testPlaceWithoutAPointIsTheTopOfThePageAsShown
#[test]
fn a_link_without_a_place_leads_to_the_top() {
    for turn in [0, 90, 180, 270] {
        for link in ["/Dest[4 0 R/Fit]", "/Dest[4 0 R/XYZ null null null]"] {
            assert_eq!(spot(link, &format!("/Rotate {turn}")), (0.0, 0.0), "{link} {turn}");
        }
    }
    assert_eq!(spot("/Dest[4 0 R/XYZ null 700 null]", ""), (0.0, 92.0));
    assert_eq!(spot("/Dest[4 0 R/XYZ 80 null null]", ""), (80.0, 0.0));
    assert_eq!(spot("/Dest[4 0 R/FitH 700]", ""), (0.0, 92.0));
    assert_eq!(spot("/Dest[4 0 R/FitV 80]", ""), (80.0, 0.0));
    assert_eq!(spot("/Dest[4 0 R/FitR 80 100 200 700]", ""), (80.0, 92.0));
    // On a page turned sideways, the horizontal coordinate decides the height.
    assert_eq!(spot("/Dest[4 0 R/XYZ null 700 null]", "/Rotate 90").1, 0.0);
}

/// Swift: testPlaceOutsideThePageStaysOnIt
#[test]
fn a_place_outside_of_the_page_stays_on_it() {
    assert_eq!(spot("/Dest[4 0 R/XYZ -50 5000 0]", ""), (0.0, 0.0));
    assert_eq!(spot("/Dest[4 0 R/XYZ 5000 -50 0]", ""), (612.0, 792.0));
}
