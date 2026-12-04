const SEARCH_MARGIN: f32 = 0.3;
const ACCEPTABLE_DISTANCE_MARGIN: f32 = 0.2;

#[derive(Debug, PartialEq)]
pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

impl Dimensions {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }
}

/// Basic dimensions for image output.
/// Maintains 8.5:11 ratio while using all characters from a page.
const DEFAULT_DIMENSIONS: Dimensions = Dimensions {
    width: 41,
    height: 79,
};
/// A page from the Library of Babel is always 80x40 chars.
pub const CANON_DIMENSIONS: Dimensions = Dimensions {
    width: 80,
    height: 40,
};

/**
 * Finds the closest resolution that matches the given aspect ratio, given a number of pixels.
 *
 * # Examples:
 * ```
 * use babel_image::resolution::{Dimensions, closest_resolution};
 *
 * assert_eq!(closest_resolution(1200, 4.0/3.0), Dimensions { width: 40, height: 30});
 * ```
 */
pub fn closest_resolution(size: u32, target_aspect_ratio: f32) -> Dimensions {
    // If the width of the exact target apsect ratio works, send that
    let mut size = size;
    let width = (size as f32 * target_aspect_ratio).sqrt().round() as u32;
    if size % width == 0 {
        return Dimensions {
            width,
            height: size / width,
        };
    }

    // Starting from 80% of the perfect width, find any resolutions
    // that use all pixels exactly and pick the best one.
    let min_search_width = (width as f32 * (1.0 - SEARCH_MARGIN)).round() as u32;
    let max_search_width = (width as f32 * (1.0 + SEARCH_MARGIN)).round() as u32;
    let mut candidates = Vec::new();

    // max value of u8, should be plenty
    // let min_distance = 0xffffffff as f32;
    loop {
        for w in min_search_width..max_search_width {
            if size % w == 0 {
                candidates.push(Dimensions {
                    width: w,
                    height: size / w,
                });
            }
        }
        size += 1;

        if let Some(result) = pick_closest(&mut candidates, target_aspect_ratio) {
            return result;
        }
    }
}

fn pick_closest(candidates: &mut Vec<Dimensions>, target_aspect_ratio: f32) -> Option<Dimensions> {
    if candidates.len() == 0 {
        return None;
    }

    // If there are multiple exact matches, pick the one with the shortest
    // distance to target aspect ratio.
    candidates.sort_by(|a, b| {
        let dist_a = dist_from_ratio(a, target_aspect_ratio);
        let dist_b = dist_from_ratio(b, target_aspect_ratio);

        dist_a.total_cmp(&dist_b)
    });

    dbg!(&candidates);

    let winner = candidates.first().expect("should have a first element");
    let margin = dist_from_ratio(winner, target_aspect_ratio) / target_aspect_ratio;

    if margin > ACCEPTABLE_DISTANCE_MARGIN {
        return None;
    }

    Some(Dimensions { ..*winner })
}

fn dist_from_ratio(d: &Dimensions, target: f32) -> f32 {
    (target - (d.width as f32 / d.height as f32)).abs()
}

pub fn fit_in_aspect_ratio(source: &Dimensions, target_aspect_ratio: f32) -> Dimensions {
    let mut width = source.width;
    let mut height = source.height;

    if target_aspect_ratio > 1.0 {
        // landscape
        height = (width as f32 / target_aspect_ratio) as u32;
    } else {
        // portrait
        width = (height as f32 * target_aspect_ratio) as u32;
    }

    Dimensions::new(width, height)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn exact_match() {
        let result = closest_resolution(1200, 4.0 / 3.0);

        assert_eq!(
            result,
            Dimensions {
                width: 40,
                height: 30
            }
        );
    }

    #[test]
    fn sample_page() {
        let result = closest_resolution(3239, 8.5 / 11.0);

        assert_eq!(
            result,
            Dimensions {
                width: 54,
                height: 60,
            }
        );
    }

    #[test]
    fn one_off_from_sample_page() {
        let result = closest_resolution(3240, 8.5 / 11.0);

        assert_eq!(
            result,
            Dimensions {
                width: 54,
                height: 60,
            }
        );
    }

    #[test]
    fn can_pick_closest() {
        let target = 20.0 / 5.0;

        let mut candidates = vec![
            Dimensions {
                width: 10,
                height: 5,
            },
            Dimensions {
                width: 20,
                height: 5,
            },
            Dimensions {
                width: 50,
                height: 5,
            },
        ];

        let expected = Dimensions { ..candidates[1] };

        let result = pick_closest(&mut candidates, target).unwrap();

        assert_eq!(result, expected);
    }

    #[test]
    fn can_find_closest_when_no_factors_in_range() {
        /* That is, if the given size cannot be even divided by any
         * numbers in the range of ideal_width +/- `SEARCH_MARGIN` (top of file)
         *
         * In that case, padding pixels are added until a match can be found
         */
        let target = 11.0 / 9.0;

        // prime number size
        let size = 97;

        let result = closest_resolution(size, target);

        assert_eq!(result, Dimensions::new(11, 9));
    }

    #[test]
    fn source_and_target_both_landscape() {
        let source_dims = Dimensions::new(750, 500);
        let target_ar = 2.0 / 1.0;

        let result = fit_in_aspect_ratio(&source_dims, target_ar);

        assert_eq!(result, Dimensions::new(750, 375));
    }

    #[test]
    fn source_and_target_both_portrait() {
        let source_dims = Dimensions::new(500, 750);
        let target_ar = 1.0 / 2.0;

        let result = fit_in_aspect_ratio(&source_dims, target_ar);

        assert_eq!(result, Dimensions::new(375, 750));
    }

    #[test]
    fn source_is_landscape_and_target_is_portrait() {
        let source_dims = Dimensions::new(400, 300);
        let target_ar = 3.0 / 4.0;

        let result = fit_in_aspect_ratio(&source_dims, target_ar);

        assert_eq!(result, Dimensions::new(225, 300));
    }

    #[test]
    fn source_is_portrait_and_target_is_landscape() {
        let source_dims = Dimensions::new(300, 400);
        let target_ar = 4.0 / 3.0;

        let result = fit_in_aspect_ratio(&source_dims, target_ar);

        assert_eq!(result, Dimensions::new(300, 225));
    }
}
