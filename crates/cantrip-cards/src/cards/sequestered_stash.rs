use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Mill five cards. Then you may put an artifact card from your graveyard on top of your library." (CR 701.17a, 608.2d): the
/// artifact card is no target, and any in the graveyard after the mill may be chosen, one just milled or one already there.
fn mill_five_then_may_put_an_artifact_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 5);
    g.end_sentence();
    library::put_a_card_from_your_graveyard_on_top(g, item, select::artifact_cards(select::up_to(1)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}").and(TAP).and(SACRIFICE_THIS),
            mill_five_then_may_put_an_artifact_on_top,
            "{4}, {T}, Sacrifice this land: Mill five cards. Then you may put an artifact card from your graveyard on top of your library.",
        ),
    ],
    ..oracle::SEQUESTERED_STASH
};
