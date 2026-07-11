//! Experimental API for an `Allocator` trait.
//!
//! While ultimately it is likely that a single `Allocator` trait will come out of this, in order to ease discussions
//! the crate is split into multiple traits, so that the design of each piece of functionality can be justified and
//! discussed separately.
//!
//! #   Memory blocks
//!
//! An implementation of `Allocator` manages memory blocks into an underlying memory pool.
//!
//! These memory blocks are identified by a `NonNull<u8>` pointer, and their alignment and size are described by a
//! `Layout` value.
//!
//! The pointers returned by an implementation of `Allocator` are guaranteed to have exclusive access to the memory
//! blocks they point to, for the lifetime of said memory blocks. This does not, however, mean that the pointers are
//! guaranteed not to be equal. In the special case of zero-sized memory blocks, multiple pointers may point to the
//! same address whilst still providing exclusive access to their memory blocks, since the memory blocks are zero-sized.
//!
//!
//! #   Compatibility
//!
//! A memory block B which can be grown, shrunk, or deallocated by an instance X of an allocator is said to be
//! compatible with X.
//!
//! At minima, any memory block allocated by X is compatible with X.
//!
//! Allocator implementations may, at their discretion, offer further compatibility guarantees. It is common, for
//! example, for clones of a common ancestor allocator to share the same underlying memory pool, so that any pointer
//! allocated by any of the clones is compatible with any other clone.

#![cfg_attr(not(test), no_std)]
//  Features.
#![feature(allocator_api)]
#![feature(associated_type_defaults)]
//  Lints.
#![deny(missing_docs)]

mod base;
mod copy;
mod copy_with;
mod in_place;

pub use base::AllocatorBase;
pub use copy::AllocatorCopy;
pub use copy_with::AllocatorCopyWith;
pub use in_place::AllocatorInPlace;

/// A convenience trait, regrouping all functionality together.
pub trait Allocator: AllocatorBase + AllocatorCopy + AllocatorCopyWith + AllocatorInPlace {}

//  #   Design notes
//
//  ##  Dyn-compatible
//
//  There is little to not cost to making `Allocator` dyn-compatible.
//
//  Even if for backward compatibility reasons, the stewards of the standard library may ultimately decide NOT to
//  guarantee that it will remain dyn-compatible, its design can _still_ be dyn-compatible in the meantime.
//
