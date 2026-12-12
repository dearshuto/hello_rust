use std::{
    alloc::{AllocError, Allocator},
    ptr::{slice_from_raw_parts_mut, NonNull},
    sync::{Arc, Mutex},
};

struct PlacementBuffer {
    buffer: Vec<u8>,
    current_head: usize,
}

struct CustomAllocator {
    buffer: Arc<Mutex<PlacementBuffer>>,
}

impl CustomAllocator {
    pub fn new() -> Self {
        Self {
            buffer: Arc::new(Mutex::new(PlacementBuffer {
                buffer: Vec::with_capacity(1024),
                current_head: 0,
            })),
        }
    }
}

unsafe impl Allocator for CustomAllocator {
    fn allocate(
        &self,
        layout: std::alloc::Layout,
    ) -> Result<std::ptr::NonNull<[u8]>, std::alloc::AllocError> {
        let size = layout.size();
        let mut buffer = self.buffer.lock().unwrap();

        let base_ptr = buffer.buffer.as_mut_ptr();
        let base_addr = base_ptr as usize;

        // 未使用領域の先頭アドレス
        let current_head_addr = base_addr
            .checked_add(buffer.current_head)
            .ok_or(AllocError)?;

        // アラインメントを切り上げる
        let aligned_addr = current_head_addr.next_multiple_of(layout.align());

        // 要求されるアラインメントを満たすために進める量
        let padding = aligned_addr - current_head_addr;

        // 割り当てに必要な容量
        let total = padding.checked_add(size).ok_or(AllocError)?;

        // 空き容量がなくなってたらエラー
        let capacity = buffer.buffer.capacity().saturating_sub(buffer.current_head);
        if capacity < total {
            return Err(AllocError);
        }

        println!("Allocate: {:?}", layout);

        // 使用した領域を進める
        buffer.current_head += total;

        let ptr = unsafe { base_ptr.add(aligned_addr - base_addr) };
        let slice = slice_from_raw_parts_mut(ptr, size);
        Ok(NonNull::<[u8]>::new(slice).unwrap())
    }

    unsafe fn deallocate(&self, _ptr: std::ptr::NonNull<u8>, _layout: std::alloc::Layout) {
        // TODO: とりあえず消さないで一方向
    }
}

fn main() {
    let mut vec: Vec<u32, CustomAllocator> = Vec::with_capacity_in(1, CustomAllocator::new());
    vec.push(1);
    vec.push(2);
    vec.push(3);
    println!("{:?}", vec);
}
