use cantrip_api::*;
use cantrip_mechanics::statics::have_lifelink;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_player_discards::<2>, "When this Aura enters, target opponent discards two cards.")
        .targets(&[targets::OPPONENT])],
    statics: &[static_ability(Layer::Ability, attach::attached_object, have_lifelink, "Enchanted creature has lifelink.")],
    ..oracle::ASPECT_OF_LAMPREY
};
