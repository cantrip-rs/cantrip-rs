use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "All creatures ... attack each combat if able" (CR 508.1d): a rule about every creature, this one too, and no ability the creatures
/// have (CR 613.11), so one that loses the double strike must attack all the same.
fn all_creatures_attack_if_able(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures,
        statics::have_double_strike,
        "All creatures have double strike and attack each combat if able.",
    )],
    attack_requirements: &[all_creatures_attack_if_able],
    ..oracle::AVATAR_OF_SLAUGHTER
};
