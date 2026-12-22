use cantrip_api::*;
use cantrip_mechanics::library::look_at_top_take_one_rest_to_graveyard;
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard." (CR 608.2d,
/// 609.3): the player chooses which as the spell resolves; a library's only card goes to the hand (the ruling, 2016-04-08).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    madness: Some(mana("{1}{U}")),
    ..oracle::NAGGING_THOUGHTS
};
