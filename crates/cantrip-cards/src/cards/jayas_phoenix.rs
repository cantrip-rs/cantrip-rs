use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "The next loyalty ability you activate this turn, when you activate it" (CR 606.2, 602.2, 603.7): a loyalty ability of any permanent
/// this ability's controller activates, the ability on the stack as the trigger's subject.
fn you_activate_a_loyalty_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::loyalty_ability_you_activated(q, me, event)?;
    Fired::about(triggers::activated_ability_on_stack(q, event)?)
}

/// "Whenever you cast a planeswalker spell" (CR 601.2i, 109.5): "you" is the owner of this card in the graveyard (CR 113.8).
fn you_cast_a_planeswalker_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Planeswalker) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Each time it triggers sets up a copy of its own (CR 603.7b), and all of them are of the one next ability.
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
            delayed::watch_for_the_next::<0>,
            "Whenever this creature deals combat damage to a player or planeswalker, copy the next loyalty ability you activate this turn when you activate it. You may choose new targets for the copy.",
        ),
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_planeswalker_spell),
            effects::may_return_this_card_to_battlefield,
            "Whenever you cast a planeswalker spell, you may return this card from your graveyard to the battlefield.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_a_loyalty_ability),
        copy::copy_the_activated_ability,
        "copy the next loyalty ability you activate this turn when you activate it. You may choose new targets for the copy.",
    )],
    ..oracle::JAYAS_PHOENIX
};
