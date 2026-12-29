use crate::plot::chart_input::given::{Column, Numbers};
use pyo3::buffer::{Element, PyBuffer};
use pyo3::intern;
use pyo3::prelude::*;

type Reader = fn(&Bound<'_, PyAny>) -> Option<Column>;

const READERS: [Reader; 10] = [
    read::<f64>,
    read::<i64>,
    read::<f32>,
    read::<i32>,
    read::<u8>,
    read::<i16>,
    read::<u16>,
    read::<u32>,
    read::<i8>,
    read::<u64>,
];

const NATIVE_ORDER: [u8; 2] = [b'@', b'='];

const RAW_BYTES: u8 = b'c';

fn is_native<T: Element>(buffer: &PyBuffer<T>) -> bool {
    match buffer.format().to_bytes() {
        [kind] => *kind != RAW_BYTES,
        [order, kind] => NATIVE_ORDER.contains(order) && *kind != RAW_BYTES,
        _ => false,
    }
}

struct Line {
    start: *const u8,
    len: usize,
    stride: isize,
}

impl Line {
    fn new<T: Element>(buffer: &PyBuffer<T>, row: usize) -> Self {
        let axis = buffer.dimensions() - 1;
        let offset = match axis {
            0 => 0,
            _ => row as isize * buffer.strides()[0],
        };

        Self {
            start: buffer.buf_ptr().cast::<u8>().wrapping_offset(offset),
            len: buffer.shape()[axis],
            stride: buffer.strides()[axis],
        }
    }

    unsafe fn copy<T: Element>(&self) -> Vec<T> {
        if self.stride == std::mem::size_of::<T>() as isize {
            let mut items = Vec::<T>::with_capacity(self.len);

            std::ptr::copy_nonoverlapping(
                self.start,
                items.as_mut_ptr().cast::<u8>(),
                self.len * std::mem::size_of::<T>(),
            );
            items.set_len(self.len);

            return items;
        }

        (0..self.len)
            .map(|at| {
                let item = self.start.wrapping_offset(at as isize * self.stride);

                item.cast::<T>().read_unaligned()
            })
            .collect()
    }
}

fn read<T: Element>(value: &Bound<'_, PyAny>) -> Option<Column>
where
    Numbers: From<Vec<T>>,
{
    let buffer = PyBuffer::<T>::get_bound(value).ok()?;

    if buffer.dimensions() == 0 {
        return None;
    }

    let is_direct = buffer.suboffsets().is_none() && is_native(&buffer);

    if !is_direct {
        return None;
    }

    let line = |row| Numbers::from(unsafe { Line::new(&buffer, row).copy::<T>() });

    match buffer.shape() {
        [_] => Some(Column::Flat(line(0))),
        [0, _] => Some(Column::Flat(Numbers::Float(Vec::new()))),
        [rows, _] => Some(Column::Rows((0..*rows).map(line).collect())),
        _ => None,
    }
}

fn exposes_memory(value: &Bound<'_, PyAny>) -> bool {
    let is_buffer = unsafe { pyo3::ffi::PyObject_CheckBuffer(value.as_ptr()) == 1 };

    is_buffer && !is_scalar(value)
}

fn is_scalar(value: &Bound<'_, PyAny>) -> bool {
    value
        .getattr(intern!(value.py(), "ndim"))
        .and_then(|axes| axes.extract::<usize>())
        .is_ok_and(|axes| axes == 0)
}

pub fn column(value: &Bound<'_, PyAny>) -> Option<Column> {
    if !exposes_memory(value) {
        return None;
    }

    READERS.iter().find_map(|read| read(value))
}
