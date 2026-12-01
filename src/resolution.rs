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
    width -= (width as f32 * 0.8).round() as u32;
    let mut candidates = Vec::new();
    while width < size / 2 {
        if size % width == 0 {
            let height = size / width;
            let distance = target_aspect_ratio - (width as f32 / height as f32);

            candidates.push(RatedDimensions {
                dimensions: Dimensions { width, height },
                distance,
            });
        }
        width += 1;
    }

    if candidates.len() == 0 {
        panic!("Figure out what to do if no exact matches exist");
    }

    // If there are multiple exact matches, pick the one with the shortest
    // distance to target aspect ratio.
    candidates.sort_by(|a, b| a.distance.total_cmp(&b.distance));

    Dimensions {
        ..candidates
            .first()
            .expect("should have a first element")
            .dimensions
    }
}

struct RatedDimensions {
    dimensions: Dimensions,
    distance: f32,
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
}
