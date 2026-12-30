use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Each of those creatures is a black Zombie in addition to its other colors and types" (CR 205.1b, 105.3): as it enters and for as long
/// as it is on the battlefield.
static A_BLACK_ZOMBIE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], adds_colors: ColorSet::of(Color::Black), ..EntersAs::NONE };

/// "Return up to two target creature cards from your graveyard to the battlefield. Each of those creatures is a black Zombie in
/// addition to its other colors and types. Put Ever After on the bottom of its owner's library." (CR 110.2a, 608.2m): the two enter
/// together, and the spell goes to the library instead of the graveyard, with no target chosen too.
fn return_them_as_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &A_BLACK_ZOMBIE_TOO, &[])?;
    g.end_sentence();
    g.put_into_library(&[item.object], LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)], return_them_as_zombies),
    ..oracle::EVER_AFTER
};
