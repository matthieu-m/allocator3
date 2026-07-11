//! Reallocation with customized copy.

use core::{alloc::Layout, num::NonZeroUsize, ptr::NonNull};

use super::AllocatorBase;

/// Customized growth and shrinkage of memory blocks.
///
/// #   Safety
///
/// -   PostConditions: the post-conditions of all associated functions hold.
pub unsafe trait AllocatorCopyWith: AllocatorBase {
    /// Attempts to grow the memory block.
    ///
    /// On success, and prior to returning, invokes `copy` so the user can decide which parts of the old memory block
    /// they wish to copy to the new memory block. The `copy` action takes 3 arguments:
    ///
    /// -   Offset: the offset of the old memory block in the memory block, or None if they are non-overlapping.
    /// -   Old: the pointer to the start of the old memory block, satisfying the `old` layout.
    /// -   New: the pointer to the start of the new memory block, satisfying the `new` layout.
    ///
    /// #   Safety
    ///
    /// -   CompatiblePointer: the memory block pointed to by `ptr` must be compatible with `self`.
    /// -   MatchingPointer: `ptr` must match _exactly_ the pointer which was returned by the allocation method. That is
    ///     it must point strictly to the first byte of the memory block.
    /// -   MatchingLayout: `old` must compare equal to the layout argument passed to the allocation method which last
    ///     allocated or modified the memory block.
    /// -   Lifetime: `ptr` must point to a usable memory block.
    /// -   Exclusive: `ptr` must have exclusive access to the underlying memory of the memory block until the end of
    ///     the call to `grow_in_place`.
    /// -   Growth: `new` must be of greater or equal size to `old`.
    ///
    /// #   Safety (sucess post-conditions)
    ///
    /// -   EndOfLife: the lifetime of the memory block pointed to by `ptr` ends.
    /// -   Layout: the memory block satisfies the specified `new` layout.
    /// -   Lifetime: the memory block is guaranteed to remain usable until it is either deallocated, or the lifetime
    ///     of `self` ends.
    /// -   Exclusive: the memory block has exclusive (noalias) access to its underlying memory until the end or its
    ///     lifetime.
    /// -   Content: prior to the call to `copy`, the initial content of the memory block is undisturbed, and the
    ///     content of the new block is uninitialized. After the call to `copy`, the content of the new memory block
    ///     is undisturbed.
    ///
    /// #   Safety (failure post-conditions)
    ///
    /// -   Layout: the memory block still satisfies the `old` layout.
    /// -   Lifetime: the memory block is guaranteed to remain usable until it is either deallocated, or the lifetime
    ///     of `self` ends.
    /// -   Exclusive: the memory block has exclusive (noalias) access to its underlying memory until the end or its
    ///     lifetime.
    /// -   Content: the initial content of the memory block is undisturbed.
    unsafe fn grow_with(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
        copy: &mut dyn FnMut(Option<NonZeroUsize>, NonNull<u8>, NonNull<u8>),
    ) -> Result<(), Self::Error> {
        debug_assert!(new.size() >= old.size(), "{new:?} is smaller than {old:?}");

        let _ = (ptr, old, new, copy);

        Err(self.default_error())
    }

    /// Attempts to grow the memory block with zero-initialized memory.
    ///
    /// #   Safety
    ///
    /// -   As per `grow_with`.
    ///
    /// #   Safety (success post-conditions)
    ///
    /// -   All the post-conditions guaranteed by `grow_with`.
    /// -   Zeroed: the content of the new memory block, minus any overlapping part with the old memory block, are
    ///     guaranteed to be zero-initialized prior to the call to copy.
    unsafe fn grow_zeroed_with(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
        copy: &mut dyn FnMut(Option<NonZeroUsize>, NonNull<u8>, NonNull<u8>),
    ) -> Result<(), Self::Error> {
        let mut copy = |offset, src, dst| {
            //  Safety:
            //  -   MatchingLayout: as per pre-conditions and post-conditions of `grow_with`.
            //  -   Lifetime: as per pre-conditions and post-conditions of `grow_with`.
            //  -   Exclusive: as per pre-conditions and post-conditions of `grow_with`.
            unsafe { zero(offset, src, old, dst, new) };

            copy(offset, src, dst);
        };

        //  Safety:
        //  -   As per pre-conditions.
        unsafe { self.grow_with(ptr, old, new, &mut copy) }
    }

    /// Attempts to shrink the memory block.
    ///
    /// #   Safety
    ///
    /// -   CompatiblePointer: the memory block pointed to by `ptr` must be compatible with `self`.
    /// -   MatchingPointer: `ptr` must match _exactly_ the pointer which was returned by the allocation method. That is
    ///     it must point strictly to the first byte of the memory block.
    /// -   MatchingLayout: `old` must compare equal to the layout argument passed to the allocation method which last
    ///     allocated or modified the memory block.
    /// -   Lifetime: `ptr` must point to a usable memory block.
    /// -   Exclusive: `ptr` must have exclusive access to the underlying memory of the memory block until the end of
    ///     the call to `shrink_in_place`.
    /// -   Shrinkage: `new` must be of less than or equal size to `old`.
    ///
    /// #   Safety (sucess post-conditions)
    ///
    /// -   EndOfLife: the lifetime of the memory block pointed to by `ptr` ends.
    /// -   Layout: the memory block satisfies the specified `new` layout.
    /// -   Lifetime: the memory block is guaranteed to remain usable until it is either deallocated, or the lifetime
    ///     of `self` ends.
    /// -   Exclusive: the memory block has exclusive (noalias) access to its underlying memory until the end or its
    ///     lifetime.
    /// -   Content: the initial content of the memory block is undisturbed within the `new` extent.
    ///
    /// #   Safety (failure post-conditions)
    ///
    /// -   Layout: the memory block still satisfies the `old` layout.
    /// -   Lifetime: the memory block is guaranteed to remain usable until it is either deallocated, or the lifetime
    ///     of `self` ends.
    /// -   Exclusive: the memory block has exclusive (noalias) access to its underlying memory until the end or its
    ///     lifetime.
    /// -   Content: the initial content of the memory block is undisturbed.
    unsafe fn shrink_with(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
        copy: &mut dyn FnMut(Option<NonZeroUsize>, NonNull<u8>, NonNull<u8>),
    ) -> Result<(), Self::Error> {
        debug_assert!(new.size() <= old.size(), "{new:?} is larger than {old:?}");

        let _ = (ptr, old, new, copy);

        Err(self.default_error())
    }

    /// Attempts to shrink the memory block with zero-initialized memory.
    ///
    /// #   Safety
    ///
    /// -   As per `shrink_with`.
    ///
    /// #   Safety (success post-conditions)
    ///
    /// -   All the post-conditions guaranteed by `shrink_with`.
    /// -   Zeroed: the content of the new memory block, minus any overlapping part with the old memory block, are
    ///     guaranteed to be zero-initialized prior to the call to copy.
    unsafe fn shrink_zeroed_with(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
        copy: &mut dyn FnMut(Option<NonZeroUsize>, NonNull<u8>, NonNull<u8>),
    ) -> Result<(), Self::Error> {
        let mut copy = |offset, src, dst| {
            //  Safety:
            //  -   MatchingLayout: as per pre-conditions and post-conditions of `shrink_with`.
            //  -   Lifetime: as per pre-conditions and post-conditions of `shrink_with`.
            //  -   Exclusive: as per pre-conditions and post-conditions of `shrink_with`.
            unsafe { zero(offset, src, old, dst, new) };

            copy(offset, src, dst);
        };

        //  Safety:
        //  -   As per pre-conditions.
        unsafe { self.shrink_with(ptr, old, new, &mut copy) }
    }
}

//
//  Implementation
//

/// #   Safety
///
/// -   MatchingLayout:
///     -   `old` must compare equal to the layout argument passed to the allocation method which last allocated or
///         modified the `src` memory block.
///     -   `new` must compare equal to the layout argument passed to the allocation method which last allocated or
///         modified the `dst` memory block.
/// -   Lifetime: `src` and `dst` must point to usable memory blocks.
/// -   Exclusive: `src` and `dst` must have exclusive access to the underlying memory of their memory block until
///     the end of the call to `zero`, with the exception that their memory blocks may overlap each others.
#[inline(always)]
unsafe fn zero(offset: Option<NonZeroUsize>, src: NonNull<u8>, old: Layout, dst: NonNull<u8>, new: Layout) {
    //  No need to zero `src`, it just makes specifying the pre-conditions easier.
    let _ = src;

    match offset {
        None => {
            //  Safety:
            //  -   Aligned: `ptr` is properly aligned, since `u8` is 1-aligned.
            //  -   Writeable: `ptr` is writeable, as per the Lifetime & Exclusive pre-conditions.
            unsafe { dst.write_bytes(0, new.size()) };
        }
        Some(offset) => {
            let offset = offset.get();

            //  Safety:
            //  -   Aligned: `ptr` is properly aligned, since `u8` is 1-aligned.
            //  -   Writeable: `ptr` is writeable, as per the Lifetime & Exclusive pre-conditions.
            unsafe { dst.write_bytes(0, offset) };

            let offset = offset + old.size();
            let extent = new.size().saturating_sub(offset);

            let ptr = unsafe { dst.add(offset) };

            //  Safety:
            //  -   Aligned: `ptr` is properly aligned, since `u8` is 1-aligned.
            //  -   Writeable: `ptr` is writeable, as per the Lifetime & Exclusive pre-conditions.
            unsafe { ptr.write_bytes(0, extent) };
        }
    }
}
