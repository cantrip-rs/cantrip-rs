use cantrip_api::*;
use cantrip_mechanics::{choose, combat, select, triggers};
use cantrip_oracle as oracle;

/// "You may put a Dragon creature card" (CR 608.2d): the word Dragon is read through this card's text (CR 612.2).
const A_DRAGON_CREATURE_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Dragon)]).called("Dragon creature");

/// "You may put a Dragon creature card from your hand onto the battlefield tapped and attacking." (CR 508.4): it attacks what its
/// controller chooses, without having been declared as an attacker.
fn put_a_dragon_onto_the_battlefield_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, hand, A_DRAGON_CREATURE_CARD)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    match combat::choose_attack_target(g, you, item.object)? {
        Some(defender) => g.put_onto_battlefield_attacking(card, you, defender, &[])?,
        // With nothing left to attack it enters tapped and never becomes an attacker (CR 508.4a).
        None => g.put_onto_battlefield(card, you, true)?,
    };
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_having_attacked_with_total_power_six),
        put_a_dragon_onto_the_battlefield_attacking,
        "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may put a Dragon creature card from your hand onto the battlefield tapped and attacking.",
    )],
    ..oracle::MINION_OF_THE_MIGHTY
};
