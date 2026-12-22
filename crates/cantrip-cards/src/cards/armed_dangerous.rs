use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 and gains double strike until end of turn." (CR 611.2a, 702.4).
fn armed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 1, Keyword::DoubleStrike)
}

pub static ARMED: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], armed),
    ..oracle::ARMED
};

/// "All creatures able to block target creature this turn do so." (CR 509.1c, 611.2c): the shared rule with Destined // Lead's Lead.
pub static DANGEROUS: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], combat::all_creatures_able_to_block_target_do_so),
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    ..oracle::DANGEROUS
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&ARMED, &DANGEROUS)),
    fuse: true,
    ..oracle::ARMED_DANGEROUS
};

pub static EXTRA: &[&CardDef] = &[&ARMED, &DANGEROUS];
