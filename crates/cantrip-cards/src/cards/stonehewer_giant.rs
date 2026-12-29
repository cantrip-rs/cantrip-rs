use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle."
/// (CR 701.23, 701.3a, 608.2d): the creature is chosen, not targeted, among those the Equipment can be attached to; with none,
/// it stays on the battlefield unattached (the rulings). The library is shuffled last, whatever was found.
fn fetch_and_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Battlefield, select::EQUIPMENT_CARD)?;
    for card in found {
        let equipment = g.put_onto_battlefield_by(card, you, false, you)?;
        let hosts: Vec<ObjectId> = g
            .permanents_of(you)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature) && g.can_attach(equipment, id))
            .collect();
        let chosen = choose::select(g, you, item.object, Purpose::Attach, hosts, select::cards(select::exactly(1)).called("creature"))?;
        if let Some(&creature) = chosen.first() {
            g.attach(equipment, creature);
        }
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        fetch_and_attach,
        "{1}{W}, {T}: Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle.",
    )],
    ..oracle::STONEHEWER_GIANT
};
