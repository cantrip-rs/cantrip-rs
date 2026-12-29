use cantrip_api::*;
use cantrip_mechanics::{affinity, attach, library};
use cantrip_oracle as oracle;

/// "Whenever an equipped creature you control attacks" (CR 508.3a, 603.2c, 301.5a): once for each creature declared as an attacker that
/// has one or more Equipment attached to it, however many (the 2023-05-12 ruling), Nahiri among them.
fn equipped_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && attach::is_equipped(q, *attacker) => Fired::PLAIN,
        _ => None,
    }
}

/// "Exile the top card of your library. You may play that card this turn. You may cast Equipment spells this way without paying their mana
/// costs." (CR 305.1, 601.3, 118.9): the card may be played for its costs, a land as the turn's land, and an Equipment card may also be
/// cast for nothing. Those are two ways to cast it, so its mana cost can still be paid.
fn exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let play = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    let equipment = PlayGrant { instead: Some(ManaCost::ZERO), spells: SpellsAllowed::Equipment, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    for card in library::exile_top_may_play(g, you, 1, you, play) {
        g.allow_play(card, you, equipment);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_equipment],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, equipped_creature_you_control_attacks),
        exile_the_top_card,
        "Whenever an equipped creature you control attacks, exile the top card of your library. You may play that card this turn. You may cast Equipment spells this way without paying their mana costs.",
    )],
    ..oracle::NAHIRI_FORGED_IN_FURY
};
