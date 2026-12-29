use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage from a source that is not a Human (CR 615.1, 205.3m): the subtype is read through the spell's words (CR 612).
fn from_non_human(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    !q.chars(d.source).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

const DAMAGE_FROM_NON_HUMANS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage from non-Human sources",
    damage: "damage",
    of_it: None,
    applies: from_non_human,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt this turn by non-Human sources.",
};

fn prevent_damage_from_non_humans(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_from_non_humans),
    granted_preventions: &[DAMAGE_FROM_NON_HUMANS],
    ..oracle::REPEL_THE_ABOMINABLE
};
