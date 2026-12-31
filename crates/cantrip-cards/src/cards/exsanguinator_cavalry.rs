use cantrip_api::*;
use cantrip_mechanics::{attach, lands, tokens};
use cantrip_oracle as oracle;

/// "Whenever a Knight you control deals combat damage to a player" (CR 603.2, 120.3, 510.2): its controller is yours, it is a
/// Knight as it dealt the damage (CR 612.2, the type word of this card's text), and the player is the damaged one. The Knight
/// that dealt it is the trigger's subject, so "that creature" is the creature that dealt the damage. This creature is a Knight
/// too, so its own combat damage to a player triggers it.
fn a_knight_you_control_hits_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let d = DamageDealt::of(event).filter(|d| d.combat && d.amount > 0 && d.controller == me.controller)?;
    let source = d.chars(q);
    let is_knight = source.has_subtype(lands::word(q, me.source, lands::sub(Subtype::Knight)));
    if matches!(d.target, Target::Player(_)) && is_knight { Fired::about(Target::Object(d.source)) } else { None }
}

/// "... put a +1/+1 counter on that creature and create a Blood token." (CR 122.1a, 111.10g): one resolution, so the counter
/// and the Blood token come from the same effect; the counter goes on the Knight that dealt the damage (the trigger's subject).
fn counter_on_that_knight_and_a_blood_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::put_counter_on_that_creature(g, item, CounterKind::PlusOne)?;
    tokens::create_blood(g, item.controller)
}

/// "Menace (This creature can't be blocked except by two or more creatures.)" (CR 702.111), "Lifelink (Damage dealt by this
/// creature also causes its controller to gain that much life.)" (CR 702.15).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace, Keyword::Lifelink]),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_knight_you_control_hits_a_player),
        counter_on_that_knight_and_a_blood_token,
        "Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter on that creature and create a Blood token.",
    )],
    ..oracle::EXSANGUINATOR_CAVALRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
