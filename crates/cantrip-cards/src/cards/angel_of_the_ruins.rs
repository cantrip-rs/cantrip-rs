use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS, typecycling};
use cantrip_oracle as oracle;

/// "Exile up to two target artifacts and/or enchantments." (CR 701.13a, 608.2b): the targets still legal as the
/// ability resolves are exiled together; one that became illegal is left alone and the other is still exiled.
fn exile_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&targets::legal_objects(g, item));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, exile_targets, "When this creature enters, exile up to two target artifacts and/or enchantments.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, 2)]),
        typecycling::ability(Subtype::Plains, mana("{2}"), "Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)"),
    ],
    ..oracle::ANGEL_OF_THE_RUINS
};
