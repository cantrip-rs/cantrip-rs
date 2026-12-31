use cantrip_api::*;
use cantrip_mechanics::{effects, plot};
use cantrip_oracle as oracle;

/// "Draw a card, then draw a card for each other instant and sorcery spell you've cast this turn" (CR 121.2): the draw comes
/// first, then the instant and sorcery spells you cast this turn are counted, countered ones too, all but this very spell: a copy of
/// it was not cast, and counts the spell it copies.
fn draw_then_draw_for_each_other_instant_and_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    let others = g
        .history()
        .casts_by(item.controller)
        .filter(|cast| cast.spell != item.object && (cast.is(CardType::Instant) || cast.is(CardType::Sorcery)))
        .count();
    effects::draw(g, item, others as u32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_then_draw_for_each_other_instant_and_sorcery),
    abilities: &[plot::plot(
        mana("{3}{U}"),
        "Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)",
    )],
    ..oracle::LOCK_AND_LOAD
};
