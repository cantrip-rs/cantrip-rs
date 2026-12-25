use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player, you gain life equal to that creature's toughness." The
/// trigger is about the creature (CR 603.2c), and its toughness is read as the ability resolves, as the layers make it or as it
/// last existed on the battlefield (CR 608.2h). Partner is the keyword of its JSON; a commander rule, not a text on this card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
        effects::gain_life_equal_to_subject_toughness,
        "Whenever a creature you control deals combat damage to a player, you gain life equal to that creature's toughness.",
    )],
    ..oracle::IKRA_SHIDIQI_THE_USURPER
};
