use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{library, pump, triggers};
use cantrip_oracle as oracle;

/// "Defending player reveals cards from the top of their library until they reveal a land card. The creature gets +1/+0 until
/// end of turn for each card revealed this way. That player puts the revealed cards into their graveyard." (CR 508.5, 701.20a,
/// 400.3): the defending player is the attacked planeswalker's controller too, the land counts, and a library with no land in
/// it is revealed whole. A creature that has left still has its cards revealed and put away.
fn reveal_to_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let Some(defender) = g.defending_player(creature) else { return Ok(()) };
    let (found, mut revealed) = library::reveal_until_n(g, defender, 1, &|q, card| q.chars(card).is(CardType::Land));
    revealed.extend(found);
    pump(g, item.object, creature, revealed.len() as i32, 0);
    g.end_sentence();
    g.put_into_graveyard(&revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            reveal_to_a_land,
            "Whenever equipped creature attacks, defending player reveals cards from the top of their library until they reveal a land card. The creature gets +1/+0 until end of turn for each card revealed this way. That player puts the revealed cards into their graveyard.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::TREPANATION_BLADE
};
