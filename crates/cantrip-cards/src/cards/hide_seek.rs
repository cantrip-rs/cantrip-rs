use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// Hide: "Put target artifact or enchantment on the bottom of its owner's library."
pub static HIDE: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], library::put_first_target_on_the_bottom),
    ..oracle::HIDE
};

/// "Search target opponent's library for a card and exile it. You gain life equal to its mana value. Then that player
/// shuffles." Any card is one that can be found, so a library with cards in it always gives one up (CR 701.23d); the library is
/// shuffled even if nothing was exiled.
fn seek(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let found = library::search(g, item.controller, opponent, item.object, SearchDestination::Exile, select::CARD)?;
    if let Some(&card) = g.exile_all(&found).first() {
        let life = g.mana_value(card) as i32;
        g.gain_life(item.controller, life);
    }
    g.shuffle(opponent);
    Ok(())
}

pub static SEEK: CardDef = CardDef { spell: spell(&[targets::OPPONENT], seek), ..oracle::SEEK };

pub static CARD: CardDef = CardDef { split: Some((&HIDE, &SEEK)), ..oracle::HIDE_SEEK };

pub static EXTRA: &[&CardDef] = &[&HIDE, &SEEK];
