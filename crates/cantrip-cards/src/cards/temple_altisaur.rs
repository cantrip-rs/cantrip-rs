use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If a source would deal damage to another Dinosaur you control" (CR 615.1, 604.1): a prevention effect of this static
/// ability, while it is on the battlefield, of damage from any source, combat or not, dealt to a permanent its controller
/// controls other than itself that is a Dinosaur - "Dinosaur" read through the words of this card's text (CR 612.2). Damage
/// to Temple Altisaur itself, to a player and to another player's Dinosaurs is not prevented.
fn to_your_other_dinosaurs(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id)
        if id != asker.source
            && q.is_on_battlefield(id)
            && q.controller(id) == asker.controller
            && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur)))
}

/// "... prevent all but 1 of that damage" (CR 615.1): of each source's damage to that Dinosaur, as the effects applied before
/// it have left it (CR 616.1f), all of it but 1 - so several sources dealing damage at once each still deal 1, and a second
/// Temple Altisaur prevents none of the 1 the first left (the rulings). Of 1 or less it prevents none.
fn all_but_one(_: &dyn Query, _: &Asker, d: &DamageEvent) -> u32 {
    d.amount - d.amount.min(1)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all but 1 of the damage to another Dinosaur you control",
        applies: to_your_other_dinosaurs,
        amount: PreventionAmount::Relative(all_but_one),
        then: None,
    }],
    ..oracle::TEMPLE_ALTISAUR
};
