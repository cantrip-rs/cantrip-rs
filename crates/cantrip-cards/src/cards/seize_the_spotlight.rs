use cantrip_api::*;
use cantrip_mechanics::{choose, haste_until_end_of_turn, players, select, tokens};
use cantrip_oracle as oracle;

/// "Each opponent chooses fame or fortune. For each player who chose fame, gain control of a creature that player controls until end of
/// turn. Untap those creatures and they gain haste until end of turn. For each player who chose fortune, you draw a card and create a
/// Treasure token." (CR 101.4, 608.2d, 611.2c): the opponents choose in turn order, each told what those before chose. Then the caster
/// chooses the creatures, one of each such player who controls any, no target; they change hands at once (CR 603.2c).
fn spotlight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != you).collect();
    let (mut famous, mut fortunes) = (Vec::new(), 0);
    let card = g.card_id(&CARD);
    players::each_in_turn(g, &opponents, |g, player| {
        match choose::option(g, player, item.object, card, 0..2)? {
            0 => famous.push(player),
            _ => fortunes += 1,
        }
        Ok(())
    })?;
    g.end_sentence();
    let mut creatures: Vec<ObjectId> = Vec::new();
    for player in famous {
        let theirs = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        creatures.extend(choose::select(g, you, item.object, Purpose::Choose, theirs, select::creature_cards(select::as_many_as_can(1)))?);
    }
    g.gain_control_of_all(item.object, &creatures, you, Duration::EndOfTurn);
    g.end_sentence();
    instruction(g, |g| {
        g.untap_together(&creatures);
        for &creature in &creatures {
            haste_until_end_of_turn(g, item.object, creature);
        }
    });
    g.end_sentence();
    for _ in 0..fortunes {
        g.draw(you, 1);
        tokens::create_treasure(g, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Fame", "Fortune"],
    spell: spell(&[], spotlight),
    ..oracle::SEIZE_THE_SPOTLIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
