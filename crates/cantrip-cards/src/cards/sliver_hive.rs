use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Activate only if you control a Sliver" (CR 602.5b): checked as the ability is activated, before its cost is paid.
/// The word "Sliver" is read through the rules text of the Hive (CR 612), so a text-changing effect changes it.
fn control_a_sliver(q: &dyn Query, asker: &Asker) -> bool {
    let sliver = q.words(asker.source).subtype(Subtype::Sliver);
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).has_subtype(sliver))
}

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Spend this mana only to cast a Sliver spell" (CR 106.6, 205.3): spells only, not the abilities of Slivers.
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Sliver]))),
            "{T}: Add one mana of any color. Spend this mana only to cast a Sliver spell.",
        ),
        // "Create a 1/1 colorless Sliver creature token" (CR 111.1): one `tokens::SLIVER` under the controller of the ability.
        ability(cost("{5}").and(TAP), tokens::create_a_sliver, "{5}, {T}: Create a 1/1 colorless Sliver creature token. Activate only if you control a Sliver.")
            .condition(control_a_sliver),
    ],
    ..oracle::SLIVER_HIVE
};
