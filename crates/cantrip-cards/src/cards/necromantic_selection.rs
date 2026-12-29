use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "It's a black Zombie in addition to its other colors and types" (CR 105.3, 205.1b): what it enters as (CR 611.2e, 614.12),
/// both words read through the spell's text (CR 612.2), for as long as it stays the object it is.
static AS_A_BLACK_ZOMBIE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], adds_colors: ColorSet::of(Color::Black), ..EntersAs::NONE };

/// "Destroy all creatures, then return a creature card put into a graveyard this way to the battlefield under your control.
/// It's a black Zombie in addition to its other colors and types. Exile Necromantic Selection." (CR 701.8a, 608.2c): the card
/// is chosen as this resolves among the creature cards the destroyed creatures became in a graveyard, anybody's (no token,
/// none that went elsewhere, CR 614.6); with none, nothing returns. The spell exiles itself either way.
fn select_the_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let destroyed = g.destroy_all(&creatures);
    let cards: Vec<ObjectId> = destroyed
        .into_objects()
        .into_iter()
        .filter(|&id| !g.obj(id).token && g.obj(id).zone.is(ZoneKind::Graveyard) && g.chars(id).is(CardType::Creature))
        .collect();
    g.end_sentence();
    let rule = select::creature_cards(select::exactly(1));
    for card in choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, cards, rule)? {
        g.put_onto_battlefield_as(card, item.controller, item, &AS_A_BLACK_ZOMBIE_TOO)?;
    }
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], select_the_dead), ..oracle::NECROMANTIC_SELECTION };
