use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever a Dragon you control is dealt damage" (CR 120.2, 603.2c): once for each Dragon you control dealt some, however
/// many sources dealt it at once (`when_dealt_damage`), the damage dealt to it lethal or not. The Dragon word is read through
/// the Dragon's words (CR 612).
fn to_a_dragon_you_control(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(id) if q.controller(id) == me.controller
        && q.chars(id).has_subtype(q.words(me.source).subtype(Subtype::Dragon)))
}

/// "Any target that isn't a Dragon" (CR 115.4, 115.1): a creature, planeswalker or battle that isn't a Dragon, or any player,
/// judged as the ability is put on the stack and again as it resolves (CR 608.2b). The Dragon word is read through the
/// Dragon's words (CR 612).
fn any_target_that_isnt_a_dragon(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANY.filter)(q, asker, t)
        && !matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dragon)))
}

/// "It deals that much damage to any target that isn't a Dragon" (CR 120.3, 608.2h): the Dragon that was dealt the damage is
/// the source, not the Wrathful Red Dragon, so its own deathtouch, lifelink and infect count; it may be gone by now, and then
/// deals the damage as it last existed (CR 113.7a). The amount is all the damage dealt to it at once.
fn it_deals_that_much_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    g.damage(dragon, item.target(0), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(to_a_dragon_you_control),
        it_deals_that_much_damage,
        "Whenever a Dragon you control is dealt damage, it deals that much damage to any target that isn't a Dragon.",
    )
    .damage_amount()
    .targets(&[TargetSpec { filter: any_target_that_isnt_a_dragon, ..targets::ANY }])],
    ..oracle::WRATHFUL_RED_DRAGON
};
