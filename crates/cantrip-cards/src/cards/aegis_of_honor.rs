use cantrip_api::*;
use cantrip_oracle as oracle;

/// "The next time an instant or sorcery spell would deal damage to you this turn" (CR 614.1a, 112.1): damage to this effect's
/// controller whose source is a spell on the stack, not an instant or sorcery card anywhere else (an ability of a card in a
/// graveyard or a hand).
fn instant_or_sorcery_spell_would_deal_damage_to_you(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d)
        if matches!(d.target, Target::Player(p) if p == asker.controller)
            && q.obj(d.source).zone.is(ZoneKind::Stack)
            && (q.chars(d.source).is(CardType::Instant) || q.chars(d.source).is(CardType::Sorcery)))
}

/// "... that spell deals that damage to its controller instead." (CR 614.1a, 614.9): the damage is dealt to the spell's
/// controller instead of to the player it would have been dealt to.
fn to_its_controller(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = Target::Player(q.controller(d.source));
    }
}

/// "{1}: The next time ... this turn ..." (CR 614.1a, 611.2c): the replacement lasts until the end of the turn and is used
/// up by the one damage event it replaces; each activation makes one.
fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        shield,
        "{1}: The next time an instant or sorcery spell would deal damage to you this turn, that spell deals that damage to its controller instead.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        instant_or_sorcery_spell_would_deal_damage_to_you,
        to_its_controller,
        "that spell deals that damage to its controller instead",
    )
    .once()
    .text("The next time an instant or sorcery spell would deal damage to you this turn, that spell deals that damage to its controller instead.")],
    ..oracle::AEGIS_OF_HONOR
};
