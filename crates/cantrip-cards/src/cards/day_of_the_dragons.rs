use cantrip_api::*;
use cantrip_mechanics::tokens::{self, DRAGON_5_5};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile all creatures you control. Then create that many 5/5 red Dragon creature tokens with flying."
/// (CR 608.2c, 111.1): the creatures you control as it resolves are exiled together, and one Dragon is made for each.
fn exile_your_creatures_then_make_that_many_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.exile_with(&creatures, g.linked(item), false);
    g.end_sentence();
    tokens::create(g, item.controller, &DRAGON_5_5, creatures.len() as u32)?;
    Ok(())
}

/// "When this enchantment leaves the battlefield, sacrifice all Dragons you control. Then return the exiled cards to the battlefield
/// under your control." (CR 701.21a, 607.2a, 608.2c): the Dragons you control as it resolves go first, the type read through the words
/// of this permanent's text (CR 612.2), so a Dragon card that comes back stays. Every card exiled with this comes back under your control,
/// whoever owns it.
fn sacrifice_all_dragons_then_return_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let dragons: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(dragon)).collect();
    g.sacrifice(item.controller, &dragons);
    g.end_sentence();
    let cards: Vec<(ObjectId, PlayerId)> = g.exiled_with(g.linked(item)).into_iter().map(|card| (card, item.controller)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_your_creatures_then_make_that_many_dragons,
            "When this enchantment enters, exile all creatures you control. Then create that many 5/5 red Dragon creature tokens with flying.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            sacrifice_all_dragons_then_return_the_exiled_cards,
            "When this enchantment leaves the battlefield, sacrifice all Dragons you control. Then return the exiled cards to the battlefield under your control.",
        ),
    ],
    ..oracle::DAY_OF_THE_DRAGONS
};

/// The 5/5 red Dragon creature token with flying that Day of the Dragons makes, one for each creature it exiled.
pub static EXTRA: &[&CardDef] = &[&DRAGON_5_5];
