//! The base functionality of memory allocation.

use core::{
    alloc::{AllocError, Layout},
    ptr::NonNull,
};

/// An implementation of `AllocatorBase` can allocate and deallocate arbitrary blocks of data described via `Layout`.
///
/// #   Safety
///
/// -   PostConditions: the post-conditions of all associated functions hold.
pub unsafe trait AllocatorBase {
    /// The type of the error returned by the allocation methods of this implementation.
    type Error: Into<AllocError> = AllocError;

    /// Returns a default allocation error.
    fn default_error(&self) -> Self::Error;

    /// Maximizes the size & alignment of the `layout` argument.
    ///
    /// An implementation of `Allocator` will not, generally, allocate a memory block of _exactly_ the alignment and
    /// size asked of it. Instead, it is likely to allocate a memory block of slightly higher alignment and size.
    ///
    /// The `maximize_layout` function will return the minimum guaranteed alignment & size of the memory block which
    /// would be allocated if `layout` was passed to any of the allocation functions of `self`.
    ///
    /// #   Safety
    ///
    /// -   Greater: the returned `layout` is guaranteed to have both a greater alignment and a greater size.
    fn maximize_layout(&self, layout: Layout) -> Layout {
        layout
    }

    /// Attempts to allocate a block of memory of the specified `layout`.
    ///
    /// #   Safety (post-conditions)
    ///
    /// -   Layout: the returned memory block satisfies the specified `layout`.
    /// -   Lifetime: the returned memory block is guaranteed to remain usable until it is either deallocated, or the
    ///     lifetime of `self` ends.
    /// -   Exclusive: the returned memory block has exclusive (noalias) access to its underlying memory until the end
    ///     of its lifetime.
    fn allocate(&self, layout: Layout) -> Result<NonNull<u8>, Self::Error>;

    /// Attempts to allocate a zero-initialized block of memory of the specified `layout`.
    ///
    /// #   Safety (post-conditions)
    ///
    /// -   All the post-conditions guaranteed by `allocate`.
    /// -   Zeroed: the returned memory block is guaranteed to be zero-initialized.
    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<u8>, Self::Error> {
        let ptr = self.allocate(layout)?;

        //  Safety:
        //  -   Aligned: `ptr` is properly aligned, since `u8` is 1-aligned.
        //  -   Writeable: `ptr` is writeable, as per the Lifetime & Exclusive post-conditions of `allocate`.
        unsafe { ptr.write_bytes(0, layout.size()) };

        Ok(ptr)
    }

    /// Deallocates the memory blocked referenced by `ptr`.
    ///
    /// After this call, the memory block is no longer usable.
    ///
    /// #   Safety
    ///
    /// -   CompatiblePointer: the memory block pointed to by `ptr` must be compatible with `self`.
    /// -   MatchingPointer: `ptr` must match _exactly_ the pointer which was returned by the allocation method. That is
    ///     it must point strictly to the first byte of the memory block.
    /// -   MatchingLayout: `layout` must compare equal to the layout argument passed to the allocation method which
    ///     last allocated or modified the memory block.
    /// -   Lifetime: `ptr` must point to a usable memory block.
    /// -   Exclusive: `ptr` must have exclusive access to the underlying memory of the memory block until the end of
    ///     the call to `deallocate`.
    ///
    /// #   Safety (post-conditions)
    ///
    /// -   EndOfLife: the lifetime of the memory block pointed to by `ptr` ends.
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout);
}

//  #   Design notes
//
//  ##  Flexible error
//
//  Flexible error types have been asked for many times.
//
//  An associated type is costless, dyn-compatible, and the `Into<AllocError>` bound ensures that all types can be
//  type-erased easily.
//
//
//  ##  Layout maximization
//
//  The current usage of a fat pointer to communicate excess size suffers from a multitude of issues:
//
//  -   Alignment: it does not communicate static guarantees about alignment. Most allocators also have minimum
//      alignment guarantees -- depending on the allocation size -- which a user can take advantage of.
//  -   Excess gotchas: it is unclear whether `grow` implementations will, or will not, copy or zero the excess bytes,
//      and doubly so when the user is allowed to pass a "flexible" layout.
//  -   Performance: an implementer of the `Allocator` trait is compelled to communicate this size, wiring it throughout
//      the design, at a possible cost.
//
//  It is much simpler, for everyone involved, to instead offer one `maximize_layout` function, and then require that
//  the exact layout passed to the previous allocation call is also used to describe the memory block in the next one.
//
//
//  ##  Zero layout
//
//  A user may pass a layout with a size of zero.
//
//  This is a convenience feature. It is expected that there will be far fewer implementations of `Allocator` than there
//  will be users of `Allocator`, and therefore the burden is deliberately shifted to implementations.
//
//  It is a quality of implementation detail whether an allocation then occurs, or not. Ideally, an implementation
//  should return a dangling pointer in such conditions, rather than actually allocating memory, but it is permissible
//  for an implementation to allocate a minimum-sized block instead.
