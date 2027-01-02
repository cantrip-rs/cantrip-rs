use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_hexproof, plus_pt};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature with deathtouch blocks or becomes blocked by this creature" (CR 509.3b, 509.3d): it is that creature that blocks
/// this one, which one put onto the battlefield blocking never does (CR 509.4), or that this one comes to block. It has deathtouch as the
/// block happens, so gaining it later does not trigger this (the ruling of 2020-01-24); each such creature is its own event.
fn a_creature_with_deathtouch_blocks_or_is_blocked_by_this(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = match *event {
        Event::Blocks { blocker, attacker, .. } if attacker == asker.source => blocker,
        _ => event.becomes_blocked_by().filter(|&(blocker, _)| blocker == asker.source)?.1,
    };
    let chars = q.chars(other);
    if chars.is(CardType::Creature) && chars.has(Keyword::Deathtouch) { Fired::about(Target::Object(other)) } else { None }
}

/// "Has hexproof and \"...\"" (CR 613.1f): both are the equipped creature's abilities.
fn have_hexproof_and_the_destroyer(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_hexproof(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[triggered(
        when_asked(EventMask::BLOCKS, a_creature_with_deathtouch_blocks_or_is_blocked_by_this),
        effects::destroy_subject,
        "Whenever a creature with deathtouch blocks or becomes blocked by this creature, destroy that creature.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_hexproof_and_the_destroyer, "Equipped creature has hexproof and \"Whenever a creature with deathtouch blocks or becomes blocked by this creature, destroy that creature.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<0, 2>, "Equipped creature gets +0/+2.").continues(),
    ],
    ..oracle::MIRROR_SHIELD
};
