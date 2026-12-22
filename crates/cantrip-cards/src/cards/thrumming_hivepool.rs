use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike_and_haste, your_of_subtype};
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{affinity, lands, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Sliver) }>],
    // "Slivers you control have double strike and haste" (CR 613.1f, layer 6): every Sliver its controller controls, the type read
    // through the words of this card's text (CR 612.2).
    statics: &[static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        have_double_strike_and_haste,
        "Slivers you control have double strike and haste.",
    )],
    abilities: &[triggered(YOUR_UPKEEP, tokens::create_two_slivers, "At the beginning of your upkeep, create two 1/1 colorless Sliver creature tokens.")],
    ..oracle::THRUMMING_HIVEPOOL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];
