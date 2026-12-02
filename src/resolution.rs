use super::Dimensions;

/**
 * Finds the closest resolution that matches the given aspect ratio, given a number of pixels.
 *
 * # Examples:
 * ```
 * use babel_image::Dimensions;
 * use babel_image::resolution::closest_resolution;
 *
 * assert_eq!(closest_resolution(1200, 4.0/3.0), Dimensions { width: 40, height: 30});
 * ```
 */
pub fn closest_resolution(size: u32, target_aspect_ratio: f32) -> Dimensions {
    // If the width of the exact target apsect ratio works, send that
    let mut width = (size as f32 * target_aspect_ratio).sqrt().round() as u32;
    dbg!(&size);
    dbg!(&width);
    if size % width == 0 {
        return Dimensions {
            width,
            height: size / width,
        };
    }

    // Starting from 80% of the perfect width, find any resolutions
    // that use all pixels exactly and pick the best one.
    width = (width as f32 * 0.8).round() as u32;
    let max_search_width = (width as f32 * 1.2).round() as u32;
    let mut candidates = Vec::new();
    for w in width..max_search_width {
        if size % w == 0 {
            candidates.push(Dimensions {
                width: w,
                height: size / w,
            });
        }
    }

    if candidates.len() == 0 {
        panic!("Figure out what to do if no exact matches exist");
    }

    pick_closest(&mut candidates, target_aspect_ratio)
}

fn pick_closest(candidates: &mut Vec<Dimensions>, target_aspect_ratio: f32) -> Dimensions {
    // If there are multiple exact matches, pick the one with the shortest
    // distance to target aspect ratio.
    candidates.sort_by(|a, b| {
        let dist_a = (target_aspect_ratio - (a.width as f32 / a.height as f32)).abs();
        let dist_b = (target_aspect_ratio - (b.width as f32 / b.height as f32)).abs();

        dist_a.total_cmp(&dist_b)
    });

    dbg!(&candidates);

    Dimensions {
        ..*candidates.first().expect("should have a first element")
    }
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
                width: 41,
                height: 79,
            }
        );
    }

    #[test]
    fn one_off_from_sample_page() {
        let result = closest_resolution(3240, 8.5 / 11.0);

        assert_eq!(
            result,
            Dimensions {
                width: 45,
                height: 72,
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

        let result = pick_closest(&mut candidates, target);

        assert_eq!(result, expected);
    }
}
