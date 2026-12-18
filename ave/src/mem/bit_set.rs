use smallvec::{SmallVec, smallvec};

use crate::mem::bit_set::Op::{Difference, Intersection};

pub type Block = u64;

const fn block_bits() -> usize {
    Block::BITS as usize
}

fn bits_to_blocks(bits_n: usize) -> usize {
    bits_n.div_ceil(Block::BITS as usize)
}

///
pub struct BitSet {
    blocks: Vec<Block>,
    capacity: usize,
}

impl BitSet {
    // TODO: Test the invariant that writing past capacity is impossible, and anything past capacity is always 0.
    //       MultiBits relies on the fact that when some sets are smaller we first assume that the rest of the last
    //       block(if capacity is not a multiple of Block::BITS) is 0 and not

    pub fn new() -> Self {
        Self {
            blocks: Vec::new(),
            capacity: 0,
        }
    }

    /// The format is guaranteed to be:
    /// - Block `i` contains bits `(i * Block::BITS)..(i * Block::BITS + Block::BITS)`.
    /// - Each block's LSB is the lowest index bit, while HSB is the highest index.
    ///
    /// Shifting are done with Rust's plain shift operators.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn with_capacity(capacity: usize) -> Self {
        let mut bitset = Self::new();
        bitset.grow(capacity);
        bitset
    }

    pub fn grow(&mut self, new_capacity: usize) {
        let blocks_size = bits_to_blocks(new_capacity);
        self.blocks.resize(blocks_size, 0);

        // If we shrinked and the new capacity is unaligned we need to reset
        // stale 1 bits that may be left in the last block.
        if new_capacity > 0
            && new_capacity < self.capacity
            && new_capacity % Block::BITS as usize != 0
        {
            let block = self.blocks.last_mut().expect("Checked that there is one");
            let first_bit_to_remove = new_capacity % Block::BITS as usize;
            for bit in first_bit_to_remove..(Block::BITS as usize) {
                *block &= !(1 << bit);
            }
        }

        self.capacity = new_capacity
    }

    /// # Safety
    /// `bit` must be in bounds, i.e. below the value of `self.capacity()`.
    pub unsafe fn set_unchecked(&mut self, bit: usize, value: bool) {
        // SAFETY: Guaranteed by caller to be in bounds.
        let block = unsafe { self.blocks.get_unchecked_mut(bit / block_bits()) };

        let mask = 1 << (bit % block_bits());
        if value {
            *block |= mask;
        } else {
            *block &= !mask;
        }
    }

    /// # Panics
    /// If the `bit` is out of bounds.
    pub fn set(&mut self, bit: usize, value: bool) {
        assert!(
            bit < self.capacity,
            "Bit {} out of bounds {}",
            bit,
            self.capacity
        );

        // SAFETY: Asserted invariant.
        unsafe {
            self.set_unchecked(bit, value);
        }
    }

    /// Sets `bit` to 1.
    ///
    /// # Panics
    /// If the `bit` is out of bounds.
    pub fn insert(&mut self, bit: usize) {
        self.set(bit, true)
    }

    /// Sets `bit` to 0.
    /// Always does nothing if out of bounds.
    pub fn remove(&mut self, bit: usize) {
        if bit >= self.capacity {
            return;
        }

        // SAFETY: Checked in bounds.
        unsafe { self.set_unchecked(bit, false) }
    }

    /// Returns the bit value as a boolean.
    /// Always returns `false` for out of bounds.
    pub fn contains(&self, bit: usize) -> bool {
        if bit >= self.capacity {
            return false;
        }

        // SAFETY: Checked in bounds.
        let block = unsafe { self.blocks.get_unchecked(bit / block_bits()) };
        let mask = 1 << (bit % block_bits());
        block & mask != 0
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Grows so that `bit` is in bounds if necessary.
    pub fn set_growing(&mut self, bit: usize, value: bool) {
        if bit >= self.capacity {
            self.grow(bit + 1);
        }

        // SAFETY: Grew capacity so bit fits.
        unsafe { self.set_unchecked(bit, value) }
    }

    pub fn insert_growing(&mut self, bit: usize) {
        self.set_growing(bit, true);
    }

    pub fn zeroes<'a>(&'a self) -> MultiBits<'a> {
        // TODO: Change to specialized Zeroes iterator when you implement
        MultiBits::zeroes(self)
    }

    pub fn ones<'a>(&'a self) -> MultiBits<'a> {
        // TODO: Change to specialized Ones iterator when you implement
        MultiBits::ones(self)
    }
}

pub struct Bits<'a> {
    set: &'a BitSet,
    block: usize,
    bit: usize,
}

#[derive(Clone, Copy)]
pub enum Op {
    /// OR
    Union,
    /// Negated AND
    Difference,
    /// AND
    Intersection,
}

#[derive(Clone, Copy)]
pub struct MultiBitsPart<'a> {
    set: &'a BitSet,
    op: Op,
}

/// A part can be either of:
/// - A single operation + set reference, like `last_result AND x`.
/// - A declaration of multiple singles, like `last_result AND (a NAND c OR d)`.
///
/// Both are expressed a bit compactly to optimize for `SmallVec`.
pub enum MultiBitsPart2<'a> {
    /// The basic next instruction
    Single { op: Op, set: &'a BitSet },
    /// A compound part is made of multiple parts that first need to be
    /// calculated.
    Compound {
        /// Operation done on the compound's result.
        op: Op,
        /// First set in the compound part.
        first: &'a BitSet,
        /// How many `Single` are in the compound part.
        rest_count: u8,
    },
}

/// # Behavior
/// - *Lazily* applies operations on the sets.
/// - You may dynamically push additional sets, under the hood we
/// use
/// - If sets of different sizes are pushed the biggest length is
/// chosen, smaller sets will be *virtually* padded with 0.
pub struct MultiBits<'a> {
    parts: SmallVec<[MultiBitsPart2<'a>; 8]>,
    /// Bit index shared for all bitsets
    bit_index: usize,
    /// The value of the current block cached after operations
    current_block: Block,
    /// The current compound block
    compound_block: Block,
    /// The maximum capacity from all the sets
    max_capacity: usize,
}

impl<'a> MultiBits<'a> {
    pub fn new() -> Self {
        Self {
            parts: SmallVec::new(),
            bit_index: 0,
            current_block: 0,
            compound_block: 0,
            max_capacity: 0,
        }
    }

    /// Returns how many sets were pushed
    pub fn pushed_count(&self) -> usize {
        self.parts.len()
    }

    /// Returns the capacity of the biggest set pushed or zero if no sets were pushed.
    pub fn max_capacity(&self) -> usize {
        self.max_capacity
    }

    /// As if you are iterating over the ones in the set.
    pub fn ones(set: &'a BitSet) -> Self {
        let mut bits = Self::new();
        bits.push(set, Intersection);
        bits
    }

    /// As if you are iterating over the zeroes in the set.
    pub fn zeroes(set: &'a BitSet) -> Self {
        let mut bits = Self::new();
        bits.push(set, Difference);
        bits
    }

    fn push_part(&mut self, part: MultiBitsPart2<'a>) {
        let set_capacity = match &part {
            MultiBitsPart2::Single { set, .. } => set.capacity(),
            MultiBitsPart2::Compound { first, .. } => first.capacity(),
        };
        if self.max_capacity < set_capacity {
            self.max_capacity = set_capacity;
        }
        self.parts.push(part);
    }

    /// If this is the first then `op` happens on a virtual all-ones set.
    pub fn push(&mut self, set: &'a BitSet, op: Op) {
        self.push_part(MultiBitsPart2::Single { set, op });
    }

    pub fn push_compound(&mut self, op: Op, first: &'a BitSet, rest: &[(Op, &'a BitSet)]) {
        self.push_part(MultiBitsPart2::Compound {
            first,
            op,
            rest_count: rest.len().try_into().expect("Why would you need >255 rest???"),
        });

        for (op, set) in rest {
            self.push(set, *op);
        }
    }

    // If `self.bit_index` is out of range for any of the sets it is considered 0, we do not panic.
    fn recalculate_current_block(&mut self) {
        let block_index = self.bit_index / Block::BITS as usize;

        self.current_block = !0;

        for part in self.parts.iter() {
            match part {
                MultiBitsPart2::Single { set, op } => {
                    // If the block doesn't exist in this set we default to 0, we assume all bits outside capacity are 0.
                    let part_block = set.blocks.get(block_index).cloned().unwrap_or(0);

                    match op {
                        Op::Union => self.current_block |= part_block,
                        Op::Difference => self.current_block &= !part_block,
                        Op::Intersection => self.current_block &= part_block,
                    }
                },
                MultiBitsPart2::Compound {
                    op,
                    first: first_set,
                    rest_count,
                } => {}
            }
        }
    }

    /// Returns `None` if reached the end of the minimum capacity and iterator should return `None`.
    #[must_use]
    fn skip_while_zero(&mut self) -> Option<()> {
        // As long as self.block_after_ops turned up 0 we can skip it and keep going
        while self.current_block == 0 {
            self.bit_index += Block::BITS as usize;
            if self.bit_index >= self.max_capacity {
                return None;
            }

            self.recalculate_current_block();
        }

        Some(())
    }
}

impl Iterator for MultiBits<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.bit_index >= self.max_capacity {
                return None;
            }

            // Recalculate self.block_after_ops if we entered a new block
            if self.bit_index % Block::BITS as usize == 0 {
                self.recalculate_current_block();
                self.skip_while_zero()?;
            }

            let old_bit_index = self.bit_index;
            self.bit_index += 1;

            if (self.current_block >> (old_bit_index % Block::BITS as usize)) & 1 == 1 {
                return Some(old_bit_index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic = "Bit 105 out of bounds 102"]
    fn insert_out_of_bounds() {
        let mut bitset = BitSet::with_capacity(102);
        bitset.insert(0);
        bitset.insert(66);
        bitset.insert(55);
        bitset.insert(Block::BITS as usize - 1);
        bitset.insert(Block::BITS as usize);
        bitset.insert(Block::BITS as usize + 1);
        bitset.insert(6);
        bitset.insert(101);
        bitset.insert(105);
    }

    /// Invariant
    #[test]
    // #[ignore = "Not important yet, because our usage is to grow up the sets usually"]
    fn grow_down_zeroes_out_stale_bits() {
        let mut bitset = BitSet::with_capacity(Block::BITS as usize + 5);
        bitset.insert(0);

        // This one is OK
        bitset.insert(Block::BITS as usize - 2);
        bitset.insert(Block::BITS as usize - 1);
        bitset.insert(Block::BITS as usize + 0);
        bitset.insert(Block::BITS as usize + 1);

        // Insert a bit that will get invalidated
        bitset.insert(Block::BITS as usize + 2);
        bitset.insert(Block::BITS as usize + 3);
        bitset.insert(Block::BITS as usize + 4);

        // Grow down to remove the previously inserted bit
        bitset.grow(Block::BITS as usize + 2);

        // Ensure the bits that are OK remain OK
        assert!(bitset.contains(Block::BITS as usize - 2));
        assert!(bitset.contains(Block::BITS as usize - 1));
        assert!(bitset.contains(Block::BITS as usize + 0));
        assert!(bitset.contains(Block::BITS as usize - 1));

        // Ensure that bit we set is now zero
        assert_eq!((bitset.blocks.last().unwrap() >> 2) & 1, 0);
        assert_eq!((bitset.blocks.last().unwrap() >> 3) & 1, 0);
        assert_eq!((bitset.blocks.last().unwrap() >> 4) & 1, 0);
    }

    #[test]
    fn insert_growing() {
        let mut bitset = BitSet::with_capacity(10);
        bitset.insert(0);
        bitset.insert_growing(66);
        bitset.insert_growing(204);

        assert!(bitset.contains(0));
        assert!(bitset.contains(66));
        assert!(bitset.contains(204));
    }

    #[test]
    fn remove_out_of_bounds_allowed() {
        let mut bitset = BitSet::with_capacity(10);
        bitset.remove(0);
        bitset.remove(66);
    }

    #[test]
    fn remove_removed() {
        let mut bitset = BitSet::with_capacity(102);
        bitset.insert(0);
        bitset.insert(66);
        bitset.insert(55);
        bitset.remove(55);
        bitset.remove(55);

        assert!(!bitset.contains(55));
    }

    #[test]
    fn insert_and_contains() {
        const INSERTS: [usize; 8] = [
            0,
            66,
            55,
            Block::BITS as usize - 1,
            Block::BITS as usize,
            Block::BITS as usize + 1,
            6,
            101,
        ];

        let mut bitset = BitSet::with_capacity(102);

        for bit in INSERTS {
            bitset.insert(bit);
        }

        for bit in INSERTS {
            assert!(bitset.contains(bit));
        }
    }

    #[test]
    fn insert_and_remove_and_contains() {
        const INSERTS: [usize; 8] = [
            0,
            66,
            55,
            Block::BITS as usize - 1,
            Block::BITS as usize,
            Block::BITS as usize + 1,
            6,
            101,
        ];
        const REMOVES: [usize; 4] = [0, 101, 55, 56];
        const CONTAINS: [usize; 5] = [
            66,
            Block::BITS as usize - 1,
            Block::BITS as usize,
            Block::BITS as usize + 1,
            6,
        ];

        let mut bitset = BitSet::with_capacity(102);

        for bit in INSERTS {
            bitset.insert(bit);
        }

        for bit in REMOVES {
            bitset.remove(bit);
        }

        for bit in CONTAINS {
            assert!(bitset.contains(bit));
        }
    }

    #[test]
    fn multi_bits_0() {
        let mut base = BitSet::with_capacity(100);
        base.insert(0);
        base.insert(1);
        base.insert(21);
        base.insert(22);
        base.insert(23);
        base.insert(55);
        base.insert(99);
        let mut neg_and = BitSet::with_capacity(100);
        neg_and.insert(22);
        neg_and.insert(23);
        let mut and = BitSet::with_capacity(100);
        and.insert(21);
        and.insert(64);
        and.insert(99);
        let mut or = BitSet::with_capacity(100);
        or.insert(56);
        or.insert(23);

        // Will get 21, 23, 56, 99

        let mut iter = MultiBits::ones(&base);
        iter.push(&neg_and, Op::Difference);
        iter.push(&and, Op::Intersection);
        iter.push(&or, Op::Union);

        let mut collected = iter.collect::<Vec<usize>>();
        collected.sort();
        assert_eq!(collected, [21, 23, 56, 99]);
    }

    #[test]
    fn multi_bits_1() {
        // Spans three blocks, mixing NegIntersection, Intersection and Union
        let mut base = BitSet::with_capacity(130);
        base.insert(3);
        base.insert(64);
        base.insert(65);
        base.insert(100);
        base.insert(127);
        base.insert(129);

        let mut neg_and = BitSet::with_capacity(130);
        neg_and.insert(64);
        neg_and.insert(129);

        let mut and = BitSet::with_capacity(130);
        and.insert(3);
        and.insert(5);
        and.insert(65);
        and.insert(100);
        and.insert(129);

        let mut or = BitSet::with_capacity(130);
        or.insert(128);

        // base & !neg_and = 3, 65, 100, 127
        // ... & and       = 3, 65, 100
        // ... | or        = 3, 65, 100, 128

        let mut iter = MultiBits::ones(&base);
        iter.push(&neg_and, Op::Difference);
        iter.push(&and, Op::Intersection);
        iter.push(&or, Op::Union);

        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [3, 65, 100, 128]);
    }

    #[test]
    fn multi_bits_skips_empty_blocks() {
        // Block 1 becomes empty after the ops, and block 3 is empty from the start,
        // so both should be skipped
        let mut base = BitSet::with_capacity(200);
        base.insert(10);
        base.insert(70);
        base.insert(150);
        base.insert(190);

        let mut and = BitSet::with_capacity(200);
        and.insert(10);
        and.insert(75);
        and.insert(150);
        and.insert(190);

        let mut neg_and = BitSet::with_capacity(200);
        neg_and.insert(150);

        // base & and      = 10, 150, 190   (70 and 75 don't overlap, block 1 is empty)
        // ... & !neg_and  = 10, 190

        let mut iter = MultiBits::ones(&base);
        iter.push(&and, Op::Intersection);
        iter.push(&neg_and, Op::Difference);

        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [10, 190]);
    }

    #[test]
    fn multi_bits_last_bit_of_full_block() {
        let mut base = BitSet::with_capacity(64);
        base.insert(0);
        base.insert(63);

        let collected = MultiBits::ones(&base).collect::<Vec<usize>>();
        assert_eq!(collected, [0, 63]);
    }

    #[test]
    fn multi_bits_empty_set() {
        let base = BitSet::with_capacity(0);

        let collected = MultiBits::ones(&base).collect::<Vec<usize>>();
        assert!(collected.is_empty());
    }

    #[test]
    fn multi_bits_smaller_pushed_set() {
        let mut base = BitSet::with_capacity(130);
        base.insert(3);
        base.insert(100);

        let mut small = BitSet::with_capacity(64);
        small.insert(3);

        let mut iter = MultiBits::ones(&base);
        iter.push(&small, Op::Intersection);

        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [3]);
    }

    #[test]
    fn multi_bits_bigger_set_included() {
        let mut base = BitSet::with_capacity(70);
        base.insert(69);

        let mut wide = BitSet::with_capacity(128);
        wide.insert(70);

        let mut iter = MultiBits::ones(&base);
        iter.push(&wide, Op::Union);

        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [69, 70]);
    }

    /// Tests when you insert around and at Block::BITS
    #[test]
    fn ones_at_boundries() {
        const BOUNDRY: usize = Block::BITS as usize;

        // Around and at BOUNDRY
        let mut base = BitSet::with_capacity(70);
        base.insert(BOUNDRY - 1);
        base.insert(BOUNDRY);
        base.insert(BOUNDRY + 1);
        let iter = base.ones();
        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [BOUNDRY - 1, BOUNDRY, BOUNDRY + 1]);

        // Only around BOUNDRY
        let mut base = BitSet::with_capacity(70);
        base.insert(BOUNDRY - 1);
        base.insert(BOUNDRY + 1);
        let iter = base.ones();
        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [63, BOUNDRY + 1]);

        // Only at BOUNDRY
        let mut base = BitSet::with_capacity(70);
        base.insert(BOUNDRY);
        let iter = base.ones();
        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [BOUNDRY]);
    }

    #[test]
    fn multi_set_ones() {
        // Around and at BOUNDRY
        let mut base = BitSet::with_capacity(100);
        base.insert(1);
        base.insert(55);
        base.insert(66);

        let iter = base.ones();
        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [1, 55, 66]);
    }

    #[test]
    fn multi_set_zeroes() {
        // Around and at BOUNDRY
        let mut base = BitSet::with_capacity(10);
        base.insert(1);
        base.insert(2);
        base.insert(4);
        base.insert(8);

        let iter = base.zeroes();
        let collected = iter.collect::<Vec<usize>>();
        assert_eq!(collected, [0, 3, 5, 6, 7, 9]);
    }

    #[test]
    fn zero_sized() {
        let base = BitSet::new();

        let mut iter = base.zeroes();
        assert!(iter.next().is_none());

        let mut iter = base.ones();
        assert!(iter.next().is_none());
    }

    #[test]
    fn weird_zeroes() {
        let mut base = BitSet::with_capacity(2);
        base.set(0, true);
        let mut iter = base.zeroes();
        assert_eq!(iter.next(), Some(1));

        let mut base = BitSet::with_capacity(1);
        base.set(0, true);
        let mut iter = base.zeroes();
        assert!(iter.next().is_none());
    }
}
