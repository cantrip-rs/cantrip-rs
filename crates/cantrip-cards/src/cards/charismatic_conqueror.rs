use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// What the opponent is asked: tapping is theirs to choose, and either answer gives something up, so neither is the default.
const TAP_IT: Question = Question::new(
    "TapPermanent",
    "tap the artifact or creature that entered?",
    "If you don't, the ability's controller creates a 1/1 white Vampire creature token with lifelink",
    "Tap it",
    "Don't tap it",
)
.no_default();

/// "Whenever an artifact or creature an opponent controls enters untapped" (CR 603.6a, 603.10): each artifact or creature,
/// token or card, that entered under the control of an opponent of this ability's controller and is untapped as it entered,
/// as the event left it. The ability is about that permanent and remembers that opponent, the "they" of its effect.
fn artifact_or_creature_an_opponent_controls_enters_untapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    let (id, they) = (*new, q.controller(*new));
    let chars = q.chars(id);
    let entered = to.is(ZoneKind::Battlefield) && !q.obj(id).tapped && (chars.is(CardType::Artifact) || chars.is(CardType::Creature));
    if entered && q.state().opponents(me.controller).any(|p| p == they) {
        return Some(Fired { subject: Target::Object(id), data: [u32::from(they.0), 0] });
    }
    None
}

/// "They may tap that permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink." (CR 701.26a,
/// 701.7a): the opponent who controlled it as it entered chooses, and taps it themselves (`tap_together_by`), whoever controls
/// it now. A permanent that has left the battlefield or is already tapped can't be tapped, so they don't, and you create the
/// token (ruling 2023-11-10).
fn they_may_tap_it_or_you_create_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(permanent) = item.subject else { return Ok(()) };
    let they = PlayerId(item.data[0] as u8);
    let mut tapped = false;
    if targets::permanent(g, permanent) && !g.obj(permanent).tapped && effects::ask_may(g, they, item.object, Purpose::Ask(&TAP_IT))? {
        g.tap_together_by(they, &[permanent]);
        tapped = g.obj(permanent).tapped;
    }
    if !tapped {
        tokens::create(g, item.controller, &tokens::VAMPIRE_LIFELINK, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_or_creature_an_opponent_controls_enters_untapped),
        they_may_tap_it_or_you_create_a_vampire,
        "Whenever an artifact or creature an opponent controls enters untapped, they may tap that permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink.",
    )],
    ..oracle::CHARISMATIC_CONQUEROR
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
