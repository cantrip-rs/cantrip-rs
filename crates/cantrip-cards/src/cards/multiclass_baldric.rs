use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{lands, party, statics};
use cantrip_oracle as oracle;

/// "Equipped creature has [keyword] if you control a [`SUBTYPE`]" (CR 613.1f): a permanent of this Equipment's controller that is that type
/// as the earlier layers made it, the type read through the source's text (CR 612.2).
fn equipped_if_you_control_a<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if !attached_object(q, source, affected, so_far) {
        return false;
    }
    let (state, you) = (q.state(), q.controller(source));
    let word = q.words(source).subtype(lands::printed(SUBTYPE));
    state.battlefield().iter().any(|&id| state.obj(id).controller == you && q.chars(id).has_subtype(word))
}

/// "As long as you have a full party, prevent all damage that would be dealt to equipped creature." (CR 604.2, 615.1, 700.8c)
fn to_equipped_creature_with_a_full_party(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.attached_to(asker.source) == Some(id)) && party::you_have_a_full_party(q, asker)
}

const TEXT: &str = "Equipped creature has lifelink if you control a Cleric, deathtouch if you control a Rogue, haste if you control a Warrior, and flying if you control a Wizard.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, equipped_if_you_control_a::<{ Subtype::Cleric as u16 }>, statics::have_lifelink, TEXT),
        static_ability(Layer::Ability, equipped_if_you_control_a::<{ Subtype::Rogue as u16 }>, statics::have_deathtouch, TEXT),
        static_ability(Layer::Ability, equipped_if_you_control_a::<{ Subtype::Warrior as u16 }>, statics::have_haste, TEXT),
        static_ability(Layer::Ability, equipped_if_you_control_a::<{ Subtype::Wizard as u16 }>, statics::have_flying, TEXT),
    ],
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to equipped creature",
        applies: to_equipped_creature_with_a_full_party,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    ..oracle::MULTICLASS_BALDRIC
};
