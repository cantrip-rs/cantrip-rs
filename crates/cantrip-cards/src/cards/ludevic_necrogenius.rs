use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, targets::filters, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "As this creature transforms into Olag, Ludevic's Hubris, it becomes a copy of a creature card exiled with it, except its name is
/// Olag, Ludevic's Hubris, it's 4/4, and it's a legendary blue and black Zombie in addition to its other colors and types. Put a
/// number of +1/+1 counters on Olag equal to the number of creature cards exiled with it" (CR 701.27i, 707.9b, 607.2a): the cards
/// exiled to pay for either face's cost, chosen among as it turns over. With none it is the printed 4/4 and gets no counters.
fn become_a_copy_of_an_exiled_creature_card(g: &mut dyn Game, asker: &Asker) -> Result<(), Suspend> {
    let olag = asker.source;
    let cards: Vec<ObjectId> = g.exiled_with(g.linked_to(asker)).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let count = cards.len() as i32;
    let rule = select::creature_cards(select::exactly(1));
    let Some(&card) = choose::select(g, asker.controller, olag, Purpose::CopyWhich, cards, rule)?.first() else { return Ok(()) };
    let words = g.words(olag);
    let (blue, black, zombie) = (words.color(Color::Blue), words.color(Color::Black), words.subtype(Subtype::Zombie));
    let copied = g.copiable_values(card);
    let values = copied.named("Olag, Ludevic's Hubris").sized(4, 4).legendary();
    copy::become_copies(g, olag, &[olag], copied, values.with_color(blue).with_color(black).with_subtype(zombie), Duration::Indefinite);
    g.add_counters(olag, CounterKind::PlusOne, count);
    Ok(())
}

/// "Transform Ludevic" (CR 701.27a): nothing if it has already transformed since the ability was activated (CR 701.27g).
fn transform_ludevic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.transform_by(item.object, item)
}

pub static BACK: CardDef = CardDef { as_transforms: Some(become_a_copy_of_an_exiled_creature_card), ..oracle::OLAG_LUDEVICS_HUBRIS };

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, effects::you_mill::<1>, "Whenever Ludevic enters or attacks, mill a card."),
        ability(
            cost("{X}{U}{U}{B}{B}").and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::creature)),
            transform_ludevic,
            "{X}{U}{U}{B}{B}, Exile X creature cards from your graveyard: Transform Ludevic. X can't be 0. Activate only as a sorcery.",
        )
        .x_cant_be_zero()
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::LUDEVIC_NECROGENIUS
};
