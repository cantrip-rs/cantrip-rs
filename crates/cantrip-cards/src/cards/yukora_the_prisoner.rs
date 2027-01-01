use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control." (CR 603.6c, 701.21a, 608.2c): together,
/// those there as the ability resolves, "Ogre" read through the text as Yukora last had it (CR 612.2).
fn sacrifice_all_non_ogres(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ogre = g.words(item.object).subtype(Subtype::Ogre);
    let doomed: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !chars.has_subtype(ogre)
        })
        .collect();
    g.sacrifice(item.controller, &doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_LEAVES, sacrifice_all_non_ogres, "When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control.")],
    ..oracle::YUKORA_THE_PRISONER
};
