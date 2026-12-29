use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_on_the_battlefield, triggers};
use cantrip_oracle as oracle;

/// "When this land enters, you gain 1 life for each Locus on the battlefield." Every Locus counts, whoever controls it, this
/// land included (its own type line makes it one), as the trigger resolves (CR 603.6a, 119.3).
fn gain_life_per_locus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let locus = lands::word(g, item.object, lands::sub(Subtype::Locus));
    let count = permanents_with_subtype_on_the_battlefield(g, locus);
    effects::gain_life(g, item, count as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, gain_life_per_locus, "When this land enters, you gain 1 life for each Locus on the battlefield."),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::GLIMMERPOST
};
