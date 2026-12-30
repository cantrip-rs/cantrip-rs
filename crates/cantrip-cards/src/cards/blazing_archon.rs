use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures can't attack you." (CR 508.1c): no creature attacks the Archon's controller. A planeswalker or a battle may still be
/// attacked.
fn creatures_cant_attack_you(_: &dyn Query, asker: &Asker, _: ObjectId, at: Target) -> bool {
    at != Target::Player(asker.controller)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[creatures_cant_attack_you],
    ..oracle::BLAZING_ARCHON
};
