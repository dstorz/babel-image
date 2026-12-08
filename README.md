# Babel Image

A Rust CLI tool to create images out of text from the [Library of Babel](https://libraryofbabel.info/). You're always going to see colorful static. But somewhere in the library is your own face looking back at you.

Unfortunately, this project was nipped in the bud in the prototype stage. [See below for the cause.](#the-fatal-problem)

The CLI tool does work, but I have canceled my plans to integrate it directly with the Library of Babel.

## Usage

`babel_image <--text-file-path <TEXT_FILE_PATH>|--image-file-path <IMAGE_FILE_PATH>>`

- When given a text file, it outputs an image to the same dir named `output.png`.
- When given an image file, it outputs the corresponding text to stdout.

There are options to set the output dimensions (eg. `-s 50x50`) or aim for a specific aspect ratio (eg. `-f 16:9`). These only apply to the text input mode.

See more with `--help`.

## Disclaimer

Created without the use of GenAI.

This is a remake a previous project in Python, now in Rust, as a learning exercise.

## The Fatal Problem

The Library of Babel website is not friendly to scraping. I attempted to search and bookmark a page for testing, but that fetch was so slow that it hit reqwest's default timeout, and even in my browser it took so long that sometimes CloudFlare would report an error.

This same issue affects searching. The app can give you the full text of a page to find, but the search operation usually times out. Even when it doesn't, the results are not links but `book.cgi` pages using non-url-based arguments. You can create a bookmark from the search result, but that operation iteself often times out. And when it doesn't, then we're back to the issue where fetching a bookmarked page times out.

In short, it's clear the Library site was not meant to be used in this way.

### The Algorithm

The reversible algorithm that the Library of Babel uses is explained [on the author's GitHub](https://github.com/librarianofbabel/libraryofbabel.info-algo).

I considered re-implementing it for this app. If I made my own search I should be able to reverse it and get a shelf, book, and page. Unfortunately it does explain how those coordinates are derived, and the source code of the Library itself is not available.

## Post-Mortem

Having a color space of only 29 colors across all of RGB is _extremely_ limiting. Take an image -> text -> back to image pipeline and the result is just barely recognizable, especially for images with continuous color ranges like photos. This is compounded by needing to compress the image to 80x40 pixels.

Speaking of those dimensions, the problem also arose that _text_ arranged in 80x40 characters looks like a portrait orientation on the screen, because letters are not square. Making each character a color and keeping everything in the same position makes an image that is landscape.

The "canon" output is also quite thin, with a 2:1 aspect ratio. Photos are often 3:2. This forced the decision between resizing and distorting the source image, or cropping then resizing. I chose to crop, and to save creating a whole interface for selecting the crop, I made the app take a crop that cuts out the center portion of one axis and preserves the other. It's a naive method that may cut out important parts of the source image. I considered adding a CLI option to adjust where the crop happens, but in the end decided against it. The user has other image editors to adjust their crop if needed.

It was still a fun experiment to make and I feel like I learned a good bit about working with Rust. There are more questions that remain to be answered. Eg. I feel like there must be a more idiomatic way to divide integers and get a float response, rather than using `as f32` and `as u32` all over the place. Honestly I probably would have saved myself some trouble by using signed integers even where they aren't needed, like image dimensions or color values.
