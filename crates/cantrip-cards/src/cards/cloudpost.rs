use cantrip_api::*;
use cantrip_mechanics::{lands, mana, permanents_with_subtype_on_the_battlefield};
use cantrip_oracle as oracle;

/// "{T}: Add {C} for each Locus on the battlefield." Every Locus counts, whoever controls it, this land included (its own type
/// line makes it one).
fn add_for_each_locus(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let locus = lands::word(g, asker.source, lands::sub(Subtype::Locus));
    let count = permanents_with_subtype_on_the_battlefield(g, locus);
    g.add_mana(asker.controller, Mana::C, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_for_each_locus), "{T}: Add {C} for each Locus on the battlefield.")],
    enters: Some(mana::enters_tapped),
    ..oracle::CLOUDPOST
};
