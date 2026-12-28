use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "All combat damage ... except combat damage that would be dealt by enchanted creatures and enchantment creatures" (CR 615.1):
/// judged of the source just before the damage would be dealt, not as Inspire Awe resolves. An enchanted creature has an Aura attached
/// (CR 303.4), an enchantment creature is both types, each as the layers have it then.
fn not_by_an_enchanted_or_enchantment_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    let source = q.chars(d.source);
    d.combat && !(source.is(CardType::Creature) && (source.is(CardType::Enchantment) || q.battlefield_source_is_enchanted(d.source)))
}

/// The prevention, then "Scry 2" as this resolves, not when damage is prevented.
fn prevent_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_listed_first_this_turn(g, item)?;
    g.end_sentence();
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_then_scry),
    granted_preventions: &[GrantedPreventionDef {
        applies: not_by_an_enchanted_or_enchantment_creature,
        text: "Prevent all combat damage that would be dealt this turn except combat damage that would be dealt by enchanted creatures and enchantment creatures.",
        ..prevention::COMBAT_DAMAGE
    }],
    ..oracle::INSPIRE_AWE
};
