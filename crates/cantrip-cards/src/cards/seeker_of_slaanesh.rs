use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Allure of Slaanesh \u{2014} Each opponent must attack with at least one creature each combat if able." (CR 508.1d, 207.2d): one
/// requirement on the whole declaration of an attacking opponent, obeyed by any creature attacking anything at all.
fn each_opponent_must_attack(_: &dyn Query, asker: &Asker, attacking: PlayerId, _: Target) -> bool {
    attacking != asker.controller
}

pub static CARD: CardDef = CardDef { attack_demands: &[each_opponent_must_attack], ..oracle::SEEKER_OF_SLAANESH };
