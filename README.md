# Stegosaurus - a steganographic message passing library for higher-level languages
## How to use

`insert_into_image` inserts the message into the file.

The parameters passed to the function are:
0. A pointer to the filename, a proper C-style string.
0. A pointer to the data array to be written into the image.
0. A length of the array.

The return codes are:

- 0 on success
- nonzero on error

`select_from_image` selects data from the given image (if there is one).

The parameters passed to the function are:
0. A pointer to the filename, a proper C-style string.
0. A pointer to the length of the message, which is 32-bit unsigned integer type of the language of your choice.
0. A pointer to a capacity of the message's container, Vec, which will need to be freed afterwards.

Return value is a pointer to the data, which must be freed afterwards.
The pointer might also be null, in which case freeing it is a UB.

After the data is extracted, one should free the vector with `free_vec` passing the pointer to the data, the length and the capacity.

The parameters passed to the function are:
0. A pointer to the Vec.
0. A pointer to the length of the message, which is 32-bit unsigned integer type of the language of your choice.
0. A pointer to a capacity of the message's container, Vec, which will need to be freed afterwards.

Return value is ().
