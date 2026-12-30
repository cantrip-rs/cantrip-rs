use cantrip_api::*;
use cantrip_mechanics::{history, targets, zone_cast_from};
use cantrip_oracle as oracle;

/// "Once each turn, you may pay {0} rather than pay the mana cost for a creature spell you cast from exile" (CR 118.9, 601.2b):
/// an alternative cost of {0} Tlincalli Hunter gives its controller while it is on the battlefield, for a creature spell cast
/// from any exile zone. It is used up by a cast paid for by it this turn (`history::permission_used_this_turn`), as Charred
/// Foyer's Warped Space is for any spell.
fn once_each_turn_creature_cast_from_exile(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.chars(spell).is(CardType::Creature)
        && zone_cast_from(q, spell) == Some(ZoneKind::Exile)
        && !history::permission_used_this_turn(q, asker)
}

/// "Exile target creature card from your graveyard. Until the end of your next turn, you may cast that card" (CR 601.3): the
/// permission is for the card that actually reaches exile (CR 400.7), and is to cast it only.
fn exile_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        g.allow_play(exiled, item.controller, PlayGrant { expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

/// The Adventure, Retrieve Prey.
pub static RETRIEVE_PREY: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], exile_and_may_cast),
    ..oracle::RETRIEVE_PREY
};

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Once each turn, you may pay {0} rather than pay the mana cost for a creature spell you cast from exile.",
        applies: once_each_turn_creature_cast_from_exile,
        cost: InsteadOfManaCost::Mana(ManaCost::ZERO),
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    adventure: Some(&RETRIEVE_PREY),
    ..oracle::TLINCALLI_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&RETRIEVE_PREY];
