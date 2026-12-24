use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, tokens};
use cantrip_oracle as oracle;

/// "Cards in graveyards": every card in any player's graveyard.
fn cards_in_graveyards(q: &dyn LayerQuery, _: ObjectId, subject: ObjectId) -> bool {
    q.state().obj(subject).zone.is(ZoneKind::Graveyard)
}

/// "... can't be the targets of spells or abilities" (CR 115.1, 601.2c, 608.2b): of any player's, its controller's included. What
/// touches a graveyard without the word "target" is not stopped.
fn of_any_spell_or_ability(_: &dyn LayerQuery, _: ObjectId, _: &Asker, _: &Chars) -> bool {
    true
}

/// "Whenever one or more creature cards are put into graveyards from anywhere" (CR 603.2c, 108.2, 400.7): a card that is a
/// creature card in the graveyard it reached, any player's, from any zone. A token or a copy is no card. It is no
/// leaves-the-battlefield ability, so it does not look back (CR 603.10a).
fn a_creature_card_is_put_into_a_graveyard(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Graveyard)
                && !q.obj(*new).token
                && !q.obj(*new).card_copy
                && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Investigate" (CR 701.16a).
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_creature_card_is_put_into_a_graveyard),
        investigate,
        "Whenever one or more creature cards are put into graveyards from anywhere, investigate. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::DENNICK_PIOUS_APPARITION
};

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(of_any_spell_or_ability), applies: cards_in_graveyards }],
    ways: &[disturb::way(cost("{2}{W}{U}"), "Disturb {2}{W}{U}")],
    back: Some(&BACK),
    ..oracle::DENNICK_PIOUS_APPRENTICE
};
