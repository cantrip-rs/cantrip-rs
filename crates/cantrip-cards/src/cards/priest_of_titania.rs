use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_on_the_battlefield;
use cantrip_oracle as oracle;

/// "{T}: Add {G} for each Elf on the battlefield." (CR 605.1a, 106.4, 205.3): one {G} for each Elf every player controls,
/// counted through the layers as the ability resolves - Priest of Titania itself among them while it is an Elf, a
/// changeling too, and a Kindred Elf that is no creature (CR 308.2) - possibly none, which adds nothing; all of it added at
/// once. "Elf" is read through its words (CR 612.2), so a text change that rewrites it changes what is counted.
fn add_green_for_each_elf(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let elf = g.words(asker.source).subtype(Subtype::Elf);
    let elves = permanents_with_subtype_on_the_battlefield(g, elf);
    g.add_mana(asker.controller, Mana::G, elves as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_green_for_each_elf), "{T}: Add {G} for each Elf on the battlefield.")],
    ..oracle::PRIEST_OF_TITANIA
};
