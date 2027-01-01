use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The rule each commander creature has (CR 613.1f): its own, so "you" is that creature's controller (CR 109.5).
    delayed: &[granted_additional_trigger(
        statics::room_of_a_dungeon_you_own_triggers_again,
        "Room abilities of dungeons you own trigger an additional time.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Room abilities of dungeons you own trigger an additional time.\"",
    )],
    ..oracle::DUNGEON_DELVER
};
