use cantrip_api::*;
use cantrip_mechanics::{combat, effects, library};
use cantrip_oracle as oracle;

const IN_EXILE: ZoneKinds = ZoneKinds::of(&[ZoneKind::Exile]);

/// "When a legendary creature you control attacks and isn't blocked" (CR 509.3g): asked once blockers have been declared, of every
/// attacking creature, one that was put onto the battlefield attacking included.
fn legendary_creature_you_control_isnt_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Unblocked { attacker, .. } = event else { return None };
    let chars = q.chars(*attacker);
    if q.controller(*attacker) == me.controller && chars.is(CardType::Creature) && chars.supertypes.legendary { Fired::PLAIN } else { None }
}

/// "If this card is exiled" (CR 603.4), asked as the ability triggers and again as it resolves. A card that left exile and came back is
/// a new object (CR 400.7).
fn this_card_is_exiled(q: &dyn Query, asker: &Asker) -> bool {
    library::is_still_exiled(q, asker.source)
}

/// "Put it onto the battlefield attacking" (CR 508.4): untapped, attacking what its controller chooses among what it could attack,
/// which need not be what the unblocked creature attacks; with nothing to attack it only enters.
fn onto_the_battlefield_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let defender = combat::choose_attack_target(g, item.controller, item.object)?.unwrap_or(Target::None);
    g.put_onto_battlefield_untapped_and_attacking(item.object, item.controller, defender)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(EXILE_THIS), effects::gain_life_and_scry::<2, 2>, "{T}, Exile Senu: You gain 2 life and scry 2."),
        triggered(
            when_asked(EventMask::UNBLOCKED, legendary_creature_you_control_isnt_blocked),
            onto_the_battlefield_attacking,
            "When a legendary creature you control attacks and isn't blocked, if this card is exiled, put it onto the battlefield attacking.",
        )
        .functions_in(IN_EXILE)
        .condition(this_card_is_exiled),
    ],
    ..oracle::SENU_KEEN_EYED_PROTECTOR
};
