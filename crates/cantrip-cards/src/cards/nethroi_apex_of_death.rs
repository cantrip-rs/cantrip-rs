use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, select, targets};
use cantrip_oracle as oracle;

/// "Any number of target creature cards with total power 10 or less from your graveyard" (CR 601.2c, 208.1): the powers are added up as
/// the targets are chosen and again as the ability resolves, when a total above 10 makes every one of them illegal (CR 608.2b).
const CREATURE_CARDS_WITH_TOTAL_POWER_10_OR_LESS: TargetSpec =
    TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE_CARD_IN_YOUR_GRAVEYARD }
        .together(select::total_power_at_most(10))
        .labelled("Creature cards to return to the battlefield");

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{4}{G/W}{B}{B}"), "Mutate {4}{G/W}{B}{B}")],
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        effects::return_targets_to_battlefield,
        "Whenever this creature mutates, return any number of target creature cards with total power 10 or less from your graveyard to the battlefield.",
    )
    .targets(&[CREATURE_CARDS_WITH_TOTAL_POWER_10_OR_LESS])],
    ..oracle::NETHROI_APEX_OF_DEATH
};
