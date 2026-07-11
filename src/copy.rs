//! Regular (copy) reallocations.

use core::{alloc::Layout, ptr::NonNull};

use super::AllocatorBase;

/// Regular growth and shrinkage of memory blocks.
///
/// #   Safety
///
/// -   PostConditions: the post-conditions of all associated functions hold.
pub unsafe trait AllocatorCopy: AllocatorBase {
    /// Attempts to grow the memory block.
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
    /// -   Layout: the returned memory block satisfies the specified `layout`.
    /// -   Lifetime: the returned memory block is guaranteed to remain usable until it is either deallocated, or the
    ///     lifetime of `self` ends.
    /// -   Exclusive: the returned memory block has exclusive (noalias) access to its underlying memory until the end
    ///     of its lifetime.
    /// -   Content: the initial content of the memory block is undisturbed, the excess bytes are uninitialized.
    ///
    /// #   Safety (failure post-conditions)
    ///
    /// -   Layout: the memory block still satisfies the `old` layout.
    /// -   Lifetime: the memory block is guaranteed to remain usable until it is either deallocated, or the lifetime
    ///     of `self` ends.
    /// -   Exclusive: the memory block has exclusive (noalias) access to its underlying memory until the end or its
    ///     lifetime.
    /// -   Content: the initial content of the memory block is undisturbed.
    unsafe fn grow(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<u8>, Self::Error> {
        debug_assert!(new.size() >= old.size(), "{new:?} is smaller than {old:?}");

        let _ = (ptr, old, new);

        Err(self.default_error())
    }

    /// Attempts to grow the memory block with zero-initialized memory.
    ///
    /// #   Safety
    ///
    /// -   As per `grow`.
    ///
    /// #   Safety (success post-conditions)
    ///
    /// -   All the post-conditions guaranteed by `grow_`.
    /// -   Zeroed: the new bytes are guaranteed to be zero-initialized.
    unsafe fn grow_zeroed(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<u8>, Self::Error> {
        //  Safety:
        //  -   As per pre-conditions.
        unsafe { self.grow(ptr, old, new)? };

        //  Safety:
        //  -   InBounds: as `old` is the layout of the memory block pointed to by `ptr` prior to its growth.
        let ptr = unsafe { ptr.add(old.size()) };

        //  Technically, it is unsound for the caller to pass `old.size() > new.size()`. Paranoia costs little, though.
        let extent = new.size().saturating_sub(old.size());

        //  Safety:
        //  -   Aligned: `ptr` is properly aligned, since `u8` is 1-aligned.
        //  -   Writeable: `ptr` is writeable, as per the Lifetime & Exclusive post-conditions of `grow`.
        unsafe { ptr.write_bytes(0, extent) };

        Ok(ptr)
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
    ///     the call to `shrink`.
    /// -   Shrinkage: `new` must be of less than or equal size to `old`.
    ///
    /// #   Safety (sucess post-conditions)
    ///
    /// -   EndOfLife: the lifetime of the memory block pointed to by `ptr` ends.
    /// -   Layout: the returned memory block satisfies the specified `layout`.
    /// -   Lifetime: the returned memory block is guaranteed to remain usable until it is either deallocated, or the
    ///     lifetime of `self` ends.
    /// -   Exclusive: the returned memory block has exclusive (noalias) access to its underlying memory until the end
    ///     of its lifetime.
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
    unsafe fn shrink(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<u8>, Self::Error> {
        debug_assert!(new.size() <= old.size(), "{new:?} is larger than {old:?}");

        let _ = (ptr, old, new);

        Err(self.default_error())
    }
}
