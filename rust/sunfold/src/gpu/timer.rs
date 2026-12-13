//! Sparse samples of the actual flight pass. Never submit an extra draw or
//! block rendering on a map. The fixed-size diagnostic uses its own queries.
use std::{cell::Cell, rc::Rc};
use wgpu::*;

#[derive(Clone, Copy)]
enum State {
    Idle,
    Pending,
    Discard,
    Ready(f64),
    Disabled,
}

pub(super) struct PassTimer {
    query: QuerySet,
    resolve: Buffer,
    readback: Buffer,
    state: Rc<Cell<State>>,
    interval: u8,
    skip: u8,
    pub sampled: bool,
}

impl PassTimer {
    pub fn new(device: &Device) -> Option<Self> {
        if !device.features().contains(Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some("Flight timer"),
                size: 16,
                usage,
                mapped_at_creation: false,
            })
        };
        Some(Self {
            query: device.create_query_set(&QuerySetDescriptor {
                label: Some("Moving flight pass"),
                ty: QueryType::Timestamp,
                count: 2,
            }),
            resolve: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            readback: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            state: Rc::new(Cell::new(State::Idle)),
            interval: 0,
            skip: 1,
            sampled: false,
        })
    }

    pub fn reset(&mut self) {
        // A mapping for the old size can finish after a resize. Let it
        // release the buffer but never apply that sample to the new size.
        self.state.set(match self.state.get() {
            State::Pending | State::Discard => State::Discard,
            State::Disabled => State::Disabled,
            _ => State::Idle,
        });
        self.skip = 1;
        self.sampled = false;
    }

    pub fn take(&self) -> f64 {
        if let State::Ready(ms) = self.state.get() {
            self.state.set(State::Idle);
            ms
        } else {
            0.
        }
    }

    pub fn due(&mut self, interval: u8) -> bool {
        // A still and a moving frame can share the same dimensions.
        // Keep a delayed idle reading out of the motion controller.
        if self.interval != interval {
            self.reset();
            self.interval = interval;
        }
        self.sampled = false;
        if interval == 0 {
            return false;
        }
        if interval > 1 && self.skip > 0 {
            self.skip -= 1;
        } else if matches!(self.state.get(), State::Idle) {
            self.skip = interval - 1;
            self.sampled = true;
        }
        self.sampled
    }

    pub fn writes(&self) -> RenderPassTimestampWrites<'_> {
        RenderPassTimestampWrites {
            query_set: &self.query,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        }
    }

    pub fn resolve(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.query, 0..2, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.readback, 0, 16);
    }

    pub fn read(&self, period: f32) {
        self.state.set(State::Pending);
        let state = self.state.clone();
        let buffer = self.readback.clone();
        self.readback
            .slice(..)
            .map_async(MapMode::Read, move |result| {
                if result.is_err() {
                    state.set(State::Disabled);
                    return;
                }
                let ms = {
                    let pair = buffer.slice(..).get_mapped_range();
                    let begin = u64::from_le_bytes(pair[..8].try_into().unwrap());
                    let end = u64::from_le_bytes(pair[8..].try_into().unwrap());
                    end.saturating_sub(begin) as f64 * f64::from(period) / 1e6
                };
                buffer.unmap();
                state.set(
                    if matches!(state.get(), State::Pending) && ms > 0. && ms <= 60000. {
                        State::Ready(ms)
                    } else {
                        State::Idle
                    },
                );
            });
    }
}
