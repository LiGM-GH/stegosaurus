use image::{ImageReader, Pixel, RgbaImage};
use itertools::Itertools;
use std::ffi::{CStr, c_char};

/// # Safety
///
/// This function is safe to call until filename is a proper c-style string and the data has
/// the len matching the last parameter.
#[no_mangle]
pub unsafe extern "C" fn insert_into_image(
    filename: *const c_char,
    array: *const u8,
    len: i32,
) -> i32 {
    let Ok(path) = CStr::from_ptr(filename).to_str() else {
        println!("Error: couldn't get string filename from this CStr");
        return 1;
    };

    insert_inner(path, array, len)
}

fn insert_inner(path: &str, array: *const u8, len: i32) -> i32 {
    let Ok(img) = ImageReader::open(path) else {
        println!("Couldn't open file!");
        return 1;
    };
    let Ok(img) = img.decode() else {
        println!("Couldn't decode file!");
        return 1;
    };

    let mut img: RgbaImage = img.into_rgba8();
    let img_len = img.pixels().count();
    let Ok(arr_len) = usize::try_from(len) else {
        println!("Couldn't convert len");
        return 1;
    };

    if arr_len >= img_len / 2 {
        println!("Image len not sufficient");
        return 1;
    }

    let chunks = img.pixels_mut().chunks(2);
    let mut iter = chunks.into_iter();

    let len_parts = [
        get_byte(len, 0),
        get_byte(len, 1),
        get_byte(len, 2),
        get_byte(len, 3),
    ];
    // dbg!(len_parts);

    for (i, mut rgba_pair) in iter.by_ref().take(len_parts.len()).enumerate() {
        let current_char: u8 = len_parts[i];

        let Some(rgba1) = rgba_pair.next() else {
            println!("Couldn't read the rgba1");
            return 1;
        };

        let channels_mut = rgba1.channels_mut();
        let Some(r1) = channels_mut.get_mut(0) else {
            return 1;
        };
        *r1 = (*r1 & 0b11111110) | get_bit(current_char, 0);
        let Some(g1) = channels_mut.get_mut(1) else {
            return 1;
        };
        *g1 = (*g1 & 0b11111110) | get_bit(current_char, 1);
        let Some(b1) = channels_mut.get_mut(2) else {
            return 1;
        };
        *b1 = (*b1 & 0b11111110) | get_bit(current_char, 2);
        let Some(a1) = channels_mut.get_mut(3) else {
            return 1;
        };
        *a1 = (*a1 & 0b11111110) | get_bit(current_char, 3);

        let Some(rgba2) = rgba_pair.next() else {
            println!("Couldn't read the rgba2");
            return 1;
        };
        let channels_mut = rgba2.channels_mut();
        let Some(r2) = channels_mut.get_mut(0) else {
            return 1;
        };
        *r2 = (*r2 & 0b11111110) | get_bit(current_char, 4);
        let Some(g2) = channels_mut.get_mut(1) else {
            return 1;
        };
        *g2 = (*g2 & 0b11111110) | get_bit(current_char, 5);
        let Some(b2) = channels_mut.get_mut(2) else {
            return 1;
        };
        *b2 = (*b2 & 0b11111110) | get_bit(current_char, 6);
        let Some(a2) = channels_mut.get_mut(3) else {
            return 1;
        };
        *a2 = (*a2 & 0b11111110) | get_bit(current_char, 7);
    }

    for (i, mut rgba_pair) in iter.enumerate().take(arr_len) {
        let current_char: u8 = unsafe { *(array.wrapping_add(i)) };

        let Some(rgba1) = rgba_pair.next() else {
            println!("Couldn't read the rgba1");
            return 1;
        };

        let channels_mut = rgba1.channels_mut();
        let Some(r1) = channels_mut.get_mut(0) else {
            return 1;
        };
        *r1 = (*r1 & 0b11111110) | get_bit(current_char, 0);
        let Some(g1) = channels_mut.get_mut(1) else {
            return 1;
        };
        *g1 = (*g1 & 0b11111110) | get_bit(current_char, 1);
        let Some(b1) = channels_mut.get_mut(2) else {
            return 1;
        };
        *b1 = (*b1 & 0b11111110) | get_bit(current_char, 2);
        let Some(a1) = channels_mut.get_mut(3) else {
            return 1;
        };
        *a1 = (*a1 & 0b11111110) | get_bit(current_char, 3);

        let Some(rgba2) = rgba_pair.next() else {
            println!("Couldn't read the rgba2");
            return 1;
        };
        let channels_mut = rgba2.channels_mut();
        let Some(r2) = channels_mut.get_mut(0) else {
            return 1;
        };
        *r2 = (*r2 & 0b11111110) | get_bit(current_char, 4);
        let Some(g2) = channels_mut.get_mut(1) else {
            return 1;
        };
        *g2 = (*g2 & 0b11111110) | get_bit(current_char, 5);
        let Some(b2) = channels_mut.get_mut(2) else {
            return 1;
        };
        *b2 = (*b2 & 0b11111110) | get_bit(current_char, 6);
        let Some(a2) = channels_mut.get_mut(3) else {
            return 1;
        };
        *a2 = (*a2 & 0b11111110) | get_bit(current_char, 7);
    }

    let Ok(_) = img.save(path) else {
        println!("Couldn't save");
        return 1;
    };

    0
}

/// # Safety
///
/// Returns pointer to a Vec.
/// To drop the returned, free_vec must be called.
#[no_mangle]
pub unsafe extern "C" fn select_from_image(
    filename: *const c_char,
    len: *mut u32,
    capacity: *mut u32,
) -> *mut u8 {
    let Ok(path) = CStr::from_ptr(filename).to_str() else {
        return std::ptr::null_mut();
    };
    let Some(mut data) = select_inner(path) else {
        return std::ptr::null_mut();
    };

    let ptr = data.as_mut_ptr();
    let Ok(the_len) = u32::try_from(data.len()) else {
        return std::ptr::null_mut();
    };
    unsafe {
        *len = the_len;
    }
    let Ok(the_capacity) = u32::try_from(data.capacity()) else {
        return std::ptr::null_mut();
    };
    unsafe {
        *capacity = the_capacity;
    }
    std::mem::forget(data);

    ptr
}

fn select_inner(path: &str) -> Option<Vec<u8>> {
    let Ok(img) = ImageReader::open(path) else {
        println!("SELECT: Couldn't open!");
        return None;
    };
    let Ok(img) = img.decode() else {
        println!("SELECT: Couldn't decode!");
        return None;
    };
    let mut img: RgbaImage = img.into_rgba8();

    let chunks = img.pixels_mut().chunks(2);
    let mut iter = chunks.into_iter();

    let mut len_parts: [u8; 4] = [0, 0, 0, 0];

    for (i, mut rgba_pair) in iter.by_ref().take(len_parts.len()).enumerate() {
        let Some(rgba1) = rgba_pair.next() else {
            println!("SELECT: Couldn't get rgba!");
            return None;
        };

        let channels_mut = rgba1.channels_mut();
        let r1 = channels_mut.get(0)?;
        len_parts[i] += (*r1 & 0b00000001) << 0;
        let g1 = channels_mut.get(1)?;
        len_parts[i] += (*g1 & 0b00000001) << 1;
        let b1 = channels_mut.get(2)?;
        len_parts[i] += (*b1 & 0b00000001) << 2;
        let a1 = channels_mut.get(3)?;
        len_parts[i] += (*a1 & 0b00000001) << 3;

        let Some(rgba2) = rgba_pair.next() else {
            println!("SELECT: Couldn't get rgba!");
            return None;
        };
        let channels_mut = rgba2.channels_mut();
        let r2 = channels_mut.get(0)?;
        len_parts[i] += (*r2 & 0b00000001) << 4;
        let g2 = channels_mut.get(1)?;
        len_parts[i] += (*g2 & 0b00000001) << 5;
        let b2 = channels_mut.get(2)?;
        len_parts[i] += (*b2 & 0b00000001) << 6;
        let a2 = channels_mut.get(3)?;
        len_parts[i] += (*a2 & 0b00000001) << 7;
    }

    let arr_len = i32_from_bytes(len_parts);
    if arr_len < 0 {
        println!("SELECT: arr_len is negative!");
        return None;
    }
    let mut data: Vec<u8> = Vec::with_capacity(arr_len as usize);

    for mut rgba_pair in iter.take(arr_len as usize) {
        let mut current_char: u8 = 0;

        let rgba1 = rgba_pair.next()?;

        let channels_mut = rgba1.channels_mut();
        let r1 = channels_mut.get(0)?;
        current_char += (*r1 & 0b00000001) << 0;
        let g1 = channels_mut.get(1)?;
        current_char += (*g1 & 0b00000001) << 1;
        let b1 = channels_mut.get(2)?;
        current_char += (*b1 & 0b00000001) << 2;
        let a1 = channels_mut.get(3)?;
        current_char += (*a1 & 0b00000001) << 3;

        let rgba2 = rgba_pair.next()?;
        let channels_mut = rgba2.channels_mut();
        let r2 = channels_mut.get(0)?;
        current_char += (*r2 & 0b00000001) << 4;
        let g2 = channels_mut.get(1)?;
        current_char += (*g2 & 0b00000001) << 5;
        let b2 = channels_mut.get(2)?;
        current_char += (*b2 & 0b00000001) << 6;
        let a2 = channels_mut.get(3)?;
        current_char += (*a2 & 0b00000001) << 7;
        data.push(current_char);
    }

    Some(data)
}

/// # Safety
///
/// Operates on a pointer to a Vec.
/// Behaviour is not defined when a passed pointer is not a Vec ptr or len passed is not the
/// actual length of the vector created.
#[no_mangle]
pub unsafe extern "C" fn free_vec(data: *mut u8, len: i32, capacity: i32) {
    let v = Vec::from_raw_parts(data, len as usize, capacity as usize);
    drop(v); // or it could be implicitly dropped
}

fn get_bit(thing: u8, bitn: u8) -> u8 {
    (thing >> bitn) & 1
}

fn get_byte(thing: i32, byten: i32) -> u8 {
    (thing >> (8 * byten)) as u8
}

fn i32_from_bytes(bytes: [u8; 4]) -> i32 {
    (bytes[0] as i32)
        + ((bytes[1] as i32) << 8)
        + ((bytes[2] as i32) << 16)
        + ((bytes[3] as i32) << 24)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ciphers_and_deciphers_bitmap() {
        let mut thing = Vec::from(b"12345678");
        let input = thing.as_mut_ptr();
        let len = thing.len();
        let path = "./some_bitmap.bmp";
        assert!(insert_inner(path, input, len as i32) == 0);
        let real_result = select_inner(path);
        assert!(real_result == Some(thing));
    }

    #[test]
    fn ciphers_and_deciphers_png() {
        let mut thing = Vec::from(b"12345678");
        let input = thing.as_mut_ptr();
        let len = thing.len();
        let path = "./example.png";
        assert!(insert_inner(path, input, len as i32) == 0);
        let real_result = select_inner(path);
        assert!(real_result.is_some());
        // dbg!(&real_result);
        assert!(real_result == Some(thing));
    }
}
