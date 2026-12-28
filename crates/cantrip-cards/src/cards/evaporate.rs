use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Evaporate deals 1 damage to each white and/or blue creature" (CR 120.3). A creature that is both white and blue is dealt the
/// damage once. The colour words are read through the words of this card's text (CR 612), so a text-changing effect changes
/// which colour is hit; each creature's colours are read through its characteristics.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        let source = item.object;
        effects::damage_each_creature_where(g, item, 1, move |g, id| {
            g.chars(id).colors.has(g.words(source).color(Color::White)) || g.chars(id).colors.has(g.words(source).color(Color::Blue))
        });
        Ok(())
    }),
    ..oracle::EVAPORATE
};
