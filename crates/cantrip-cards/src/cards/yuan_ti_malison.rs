use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as it's attacking alone" (CR 506.5): it is the only creature attacking.
fn itself_while_attacking_alone(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && matches!(q.state().attackers.as_slice(), [only] if only.id == source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::venture_into_the_dungeon, "Whenever this creature deals combat damage to a player, venture into the dungeon.")],
    statics: &[static_ability(Layer::Ability, itself_while_attacking_alone, statics::have_cant_be_blocked, "This creature can't be blocked as long as it's attacking alone.")],
    ..oracle::YUAN_TI_MALISON
};
