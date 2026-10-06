//! Bin-proto implementations for heapless types

use crate::{
    len_type::LenType,
    vec::{VecInner, VecStorage, VecStorageInner},
};
use bin_proto::{BitDecode, BitEncode, BitRead, BitWrite, Endianness, Error, Result, Untagged};
use core::mem::MaybeUninit;

impl<E, Ctx, T, LenT: LenType, S: VecStorage<T> + ?Sized> BitEncode<E, Ctx, Untagged>
    for VecInner<T, LenT, S>
where
    E: Endianness,
    T: BitEncode<E, Ctx>,
{
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, tag: Untagged) -> Result<()>
    where
        W: BitWrite + ?Sized,
    {
        <[T] as BitEncode<_, _, _>>::encode(self.as_slice(), write, ctx, tag)
    }
}

impl<E, Ctx, T, LenT: LenType, const N: usize> BitDecode<E, Ctx, Untagged>
    for VecInner<T, LenT, VecStorageInner<[MaybeUninit<T>; N]>>
where
    E: Endianness,
    T: BitDecode<E, Ctx>,
{
    fn decode<R>(read: &mut R, ctx: &mut Ctx, _tag: Untagged) -> Result<Self>
    where
        R: BitRead + ?Sized,
    {
        let mut values = Self::new();

        for item in bin_proto::util::decode_items_to_eof::<_, E, _, _>(read, ctx) {
            values
                .push(item?)
                .map_err(|_| Error::msg("insufficient capacity"))?;
        }

        Ok(values)
    }
}
