use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever a Dinosaur you control is dealt damage" (CR 120.2, 603.2c): once for each Dinosaur you control dealt some, however
/// many sources dealt it at once (`when_dealt_damage`; the card's rulings), the damage dealt to it lethal or not. The Dinosaur word
/// is read through the Raptors' words (CR 612).
fn to_a_dinosaur_you_control(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(id) if q.controller(id) == me.controller
        && q.chars(id).has_subtype(q.words(me.source).subtype(Subtype::Dinosaur)))
}

/// "Any target that isn't a Dinosaur" (CR 115.4, 115.1): a creature, planeswalker or battle that isn't a Dinosaur, or any player
/// (the card's ruling), judged as the ability is put on the stack and again as it resolves (CR 608.2b). The Dinosaur word is read
/// through the Raptors' words (CR 612).
fn any_target_that_isnt_a_dinosaur(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANY.filter)(q, asker, t)
        && !matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur)))
}

/// "It deals that much damage to any target that isn't a Dinosaur" (CR 120.3, 608.2h): the Dinosaur that was dealt the damage is
/// the source, not the Raptors, so its own deathtouch, lifelink and infect count; it may be gone by now, and then deals the damage
/// as it last existed (CR 113.7a). The amount is all the damage dealt to it at once.
fn it_deals_that_much_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dinosaur) = item.subject else { return Ok(()) };
    g.damage(dinosaur, item.target(0), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(to_a_dinosaur_you_control),
        it_deals_that_much_damage,
        "Whenever a Dinosaur you control is dealt damage, it deals that much damage to any target that isn't a Dinosaur.",
    )
    .damage_amount()
    .targets(&[TargetSpec { filter: any_target_that_isnt_a_dinosaur, ..targets::ANY }])],
    ..oracle::WRATHFUL_RAPTORS
};
