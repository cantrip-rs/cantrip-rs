use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, tokens, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +2/+0." (CR 613.4c, layer 7c, on the Equipment's attached creature, CR 301.5c).
/// "Whenever equipped creature attacks, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and 'This token
/// can't block.'" (CR 603.2). "Equip {2}{W}" (CR 702.6a) is the equip ability written by the helper.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ATTACKS, triggers::equipped_creature_attacks),
            tokens::create_phyrexian_mites::<1>,
            "Whenever equipped creature attacks, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\"",
        ),
        attach::equip(mana("{2}{W}"), "Equip {2}{W}"),
    ],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::INFESTED_FLESHCUTTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
