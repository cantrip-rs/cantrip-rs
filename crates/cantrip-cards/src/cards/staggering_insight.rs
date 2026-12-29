use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Has lifelink and [the quoted ability]": one part in layer 6.
fn has_lifelink_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_lifelink(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

/// The quoted ability is the creature's, so "you" draws for the creature's controller (CR 109.5, 113.8); two of these Auras
/// give two of it (the ruling, 2020-01-24). One effect in layers 6 and 7c (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::draw_a_card,
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, has_lifelink_and_the_ability, "Enchanted creature has lifelink and \"Whenever this creature deals combat damage to a player, draw a card.\""),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1.").continues(),
    ],
    ..oracle::STAGGERING_INSIGHT
};
