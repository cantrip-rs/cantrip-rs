use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ExileForDamage", "exile cards from the top of your library?", "Exile that many cards; you may play them until the end of your next turn", "Exile them", "Don't").no_default();

/// "Whenever a creature is dealt damage" (CR 120.2, 603.2c): any creature, whoever controls it or the Enchantment, the damage it is
/// dealt at once (`.damage_amount()`) and the creature the subject (`when_dealt_damage`).
fn to_a_creature(q: &dyn Query, _: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt) if q.chars(hurt).is(CardType::Creature))
}

/// "Its controller may exile that many cards from the top of their library. They may play those cards until the end of their next turn":
/// the creature's controller as it was dealt the damage (the creature may have died of it, CR 603.10a), not the Enchantment's, is
/// asked, exiles the cards, and may play them until the end of their own next turn (CR 514.2). A library with fewer cards exiles what it has.
fn exile_that_many_and_play_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(hurt) = item.subject.object() else { return Ok(()) };
    let player = g.state().obj(hurt).controller;
    if effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))? {
        library::exile_top_play_until_end_of_next_turn(g, player, item.matched_damage_amount() as usize);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(to_a_creature),
        exile_that_many_and_play_them,
        "Whenever a creature is dealt damage, its controller may exile that many cards from the top of their library. They may play those cards until the end of their next turn.",
    )
    .damage_amount()],
    ..oracle::EXPEDITED_INHERITANCE
};
