use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

fn have_flying_and_the_trigger(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        have_flying_and_the_trigger,
        "Enchanted creature has flying and \"Whenever this creature deals combat damage to a player, venture into the dungeon.\"",
    )],
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::venture_into_the_dungeon, "Whenever this creature deals combat damage to a player, venture into the dungeon.")],
    ..oracle::FLY
};
