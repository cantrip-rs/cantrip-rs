use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The keyword and the quoted ability are one effect in layer 6 (CR 613.1f).
fn have_menace_and_the_trigger(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_menace(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_menace_and_the_trigger,
        "Enchanted creature has menace and \"Whenever this creature deals combat damage to a player, create a Treasure token.\"",
    )],
    abilities: &[triggered(triggers::ATTACHED_CREATURE_DIES, effects::draw_a_card, "When enchanted creature dies, draw a card.")],
    // The enchanted creature's own ability, so its controller creates the token (CR 113.8).
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        tokens::create_a_treasure,
        "Whenever this creature deals combat damage to a player, create a Treasure token.",
    )],
    ..oracle::STICKY_FINGERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
