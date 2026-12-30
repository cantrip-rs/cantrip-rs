use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Eternity Gate \u{2014} Whenever this Vehicle attacks, mill three cards. For each creature card milled this way, create a 2/2 black
/// Necron Warrior artifact creature token" (CR 603.2, 701.17, 111.1): the cards milled are looked at where they went, wherever a
/// replacement effect sent them (the owner's ruling, 2026-12-29).
fn eternity_gate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 3).milled;
    let creatures = milled.iter().filter(|&&id| g.chars(id).is(CardType::Creature)).count() as u32;
    tokens::create(g, item.controller, &tokens::NECRON_WARRIOR, creatures).map(|_| ())
}

/// Flying and indestructible are printed. Crew 4 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, eternity_gate, "Eternity Gate \u{2014} Whenever this Vehicle attacks, mill three cards. For each creature card milled this way, create a 2/2 black Necron Warrior artifact creature token."),
        crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::NECRON_MONOLITH
};

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];
