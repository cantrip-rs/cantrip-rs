use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "All creatures attack each combat if able." (CR 508.1d): a rule of the Hellkite's about every creature, whoever controls it, and no
/// ability the creatures have (CR 613.11), so one that has lost all its abilities must attack too.
fn all_creatures_attack_if_able(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

/// "{1}{R}: Attacking creatures get +1/+0 until end of turn." (CR 611.2c): the creatures attacking as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        effects::attacking_creatures_get_until_end_of_turn::<1, 0>,
        "{1}{R}: Attacking creatures get +1/+0 until end of turn.",
    )],
    attack_requirements: &[all_creatures_attack_if_able],
    ..oracle::WARMONGER_HELLKITE
};
