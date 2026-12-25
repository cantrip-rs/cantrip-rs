use cantrip_api::*;
use cantrip_mechanics::{manifest, statics, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "As long as you control no other creatures" (CR 604.1, 613.1f): this creature itself, while no other creature on the battlefield is
/// under its controller's control as the earlier layers made them.
fn itself_while_you_control_no_other_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
        && !q.state().battlefield().iter().any(|&id| id != source && q.controller(id) == q.controller(source) && q.chars(id).is(CardType::Creature))
}

/// "Exile it and the top card of your library in a face-down pile, shuffle that pile, then manifest those cards" (CR 406.3, 701.40a):
/// this creature only while it is on the battlefield, else the library's card alone (the ruling), all under the control of the
/// ability's controller. A token is exiled and is no card to manifest (CR 111.7).
fn exile_it_and_the_top_card_then_manifest_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut pile: Vec<ObjectId> = Vec::new();
    if g.is_on_battlefield(item.object) {
        pile.push(item.object);
    }
    pile.extend(top_of_library(g, item.controller, 1));
    manifest::exile_in_a_shuffled_pile_then_manifest(g, item.controller, &pile)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        exile_it_and_the_top_card_then_manifest_them,
        "When this creature deals combat damage to a player, exile it and the top card of your library in a face-down pile, shuffle that pile, then manifest those cards.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_no_other_creatures,
        statics::have_cant_be_blocked,
        "This creature can't be blocked as long as you control no other creatures.",
    )],
    ..oracle::JESKAI_INFILTRATOR
};
