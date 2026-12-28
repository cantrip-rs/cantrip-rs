use cantrip_api::*;
use cantrip_oracle as oracle;

/// "No card in your starting deck has more than one of the same mana symbol in its mana cost" (CR 702.139a, 107.4): each symbol exactly,
/// so {R}, {R/G} and {2/R} are three different ones, {X}{X} is two of one (the rulings) and a number is one symbol whatever it is.
fn no_symbol_twice(q: &dyn Query, deck: &StartingDeck) -> bool {
    deck.cards.iter().all(|&card| {
        let def = q.card(q.chars(card).card);
        let c = &def.cost;
        let mixed = c.hybrid.kinds().map(|(_, n)| n).chain(c.hybrid_phyrexian.map(u32::from));
        let mut symbols = [c.snow, u32::from(c.x)].into_iter().chain(c.symbols).chain(c.twobrid).chain(c.phyrexian).chain(mixed);
        // A split card's symbols are the separate ones of its halves, whose numbers its combined mana cost adds (CR 709.4b: Fire // Ice has
        // {1} twice, {1} and {2} are two symbols).
        let same_number = def.split.is_some_and(|(left, right)| left.cost.generic > 0 && left.cost.generic == right.cost.generic);
        !symbols.any(|n| n > 1) && !same_number
    })
}

pub static CARD: CardDef = CardDef {
    companion: Some(no_symbol_twice),
    abilities: &[mana_ability(
        TAP,
        add_each(&[Mana::W, Mana::U, Mana::B, Mana::R, Mana::G]).only_for(ManaRestriction::NotGeneric),
        "{T}: Add {W}{U}{B}{R}{G}. This mana can't be spent to pay generic mana costs.",
    )],
    ..oracle::JEGANTHA_THE_WELLSPRING
};
