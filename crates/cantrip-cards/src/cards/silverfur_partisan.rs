use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery spell" (CR 115.1, 603.2c): a permanent on
/// the battlefield its controller controls that is a Wolf or Werewolf, becoming the target of a spell (not an ability) that is an
/// instant or sorcery, anyone's.
fn wolf_you_control_targeted_by_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), by, ability: false, .. }
            if q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller
                && targets::is_wolf_or_werewolf(q, me.source, *t)
                && (q.chars(*by).is(CardType::Instant) || q.chars(*by).is(CardType::Sorcery)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, wolf_you_control_targeted_by_instant_or_sorcery),
        tokens::create_a_wolf,
        "Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery spell, create a 2/2 green Wolf creature token.",
    )],
    ..oracle::SILVERFUR_PARTISAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
