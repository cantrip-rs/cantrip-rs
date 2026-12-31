use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, library::{self, Rest}, triggers};
use cantrip_oracle as oracle;

/// "Whenever you attack, look at the top four cards of your library. You may reveal a Hero card from among them and put that card
/// into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4). The Hero filter is the
/// card's Hero subtype; the rest go to the bottom in a random order, so nobody is asked for an order.
fn look_for_a_hero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hero = g.words(item.object).subtype(Subtype::Hero);
    let wanted = |c: &Chars| c.has_subtype(hero);
    library::look_at_top(g, item.controller, item.object, 4, (0, 1), true, wanted, Rest::BottomRandom).map(drop)
}

/// "Hero spells you cast cost {1} less to cast." The shared `subtype_spells_you_cast`, as Herald of Slaanesh's Demon spells.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        look_for_a_hero,
        "Whenever you attack, look at the top four cards of your library. You may reveal a Hero card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Hero) }>],
    ..oracle::DIRECTOR_NICK_FURY
};
