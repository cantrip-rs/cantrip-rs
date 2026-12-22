use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "{3}{U}: Target Merfolk can't be blocked this turn." (CR 115.1, 109.2, 205.3m): a Merfolk permanent under any player's
/// control, not only a creature, as the target; the effect is `effects::target_creature_cant_be_blocked_this_turn`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            tokens::create_hexproof_merfolk::<2>,
            "When this enchantment enters, create two 1/1 blue Merfolk creature tokens with hexproof. (They can't be the targets of spells or abilities your opponents control.)",
        ),
        ability(
            Cost::mana(mana("{3}{U}")),
            effects::target_creature_cant_be_blocked_this_turn,
            "{3}{U}: Target Merfolk can't be blocked this turn.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Merfolk) }>)]),
    ],
    ..oracle::AQUATIC_INCURSION
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK_HEXPROOF];
