use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Put up to one target card from your graveyard on the bottom of your library. Draw a card." (CR 608.2c): the card goes
/// down first, then the draw. The Bauble is still on the battlefield as the target is chosen, before its cost is paid (CR 601.2c,
/// 602.2b), so it is never that card. With a target that has become illegal the ability doesn't resolve (CR 608.2b).
fn bottom_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::put_first_target_on_the_bottom(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), bottom_then_draw, "{T}, Sacrifice this artifact: Put up to one target card from your graveyard on the bottom of your library. Draw a card.")
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD.optional()])],
    ..oracle::CONJURERS_BAUBLE
};
