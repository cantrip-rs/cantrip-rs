use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "This creature can attack players who attacked you during their last turn as though it didn't have defender" (CR 702.3b,
/// 609.4): this creature alone, and only an attack on a player - never on a planeswalker or battle, which is attacked apart
/// from its controller or protector (CR 508.1b) - who declared a creature attacking its controller, the player, in their most
/// recent turn (`history::attacked_you_during_their_last_turn`). "You" is whoever controls it now. It keeps defender for
/// everything else.
fn may_attack_who_attacked_you(q: &dyn Query, asker: &Asker, creature: ObjectId, defender: Target) -> bool {
    creature == asker.source
        && matches!(defender, Target::Player(player) if history::attacked_you_during_their_last_turn(q, player, asker.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets_and_gains_indestructible::<3, 3>,
        "Whenever this creature attacks, it gets +3/+3 and gains indestructible until end of turn.",
    )],
    attacks_despite_defender: &[may_attack_who_attacked_you],
    ..oracle::WEATHERED_SENTINELS
};
