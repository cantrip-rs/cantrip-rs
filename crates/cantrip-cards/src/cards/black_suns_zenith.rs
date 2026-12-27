use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put X -1/-1 counters on each creature. Shuffle Black Sun's Zenith into its owner's library." (CR 107.3, 122.1a,
/// 608.2c, 701.24a): the counters go on every creature at once, then the card goes from the stack into its owner's
/// library, whoever cast it. A spell that doesn't resolve goes to the graveyard instead (the ruling).
fn zenith(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, item.x as i32);
    g.end_sentence();
    effects::shuffle_this_into_its_owners_library(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], zenith), ..oracle::BLACK_SUNS_ZENITH };
