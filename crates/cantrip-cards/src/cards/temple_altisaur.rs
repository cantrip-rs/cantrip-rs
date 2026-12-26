use cantrip_api::*;
use cantrip_mechanics::prevention;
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

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all but 1 of the damage to another Dinosaur you control",
        applies: to_your_other_dinosaurs,
        amount: PreventionAmount::Relative(prevention::all_but_one),
        then: None,
    }],
    ..oracle::TEMPLE_ALTISAUR
};
