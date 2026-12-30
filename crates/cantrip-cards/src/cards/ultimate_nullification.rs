use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Exile all creatures and graveyards" (CR 406.2): every creature on the battlefield and every card in every graveyard, at once. "Put
/// Ultimate Nullification on the bottom of its owner's library" (CR 608.2n): the spell itself, in place of its owner's graveyard; a
/// copy ceases to exist (CR 707.10a).
fn exile_creatures_and_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut all = effects::creatures_on_the_battlefield(g);
    for player in g.state().seats() {
        all.extend(g.state().graveyard_cards(player));
    }
    g.exile_all(&all);
    g.end_sentence();
    g.put_into_library(&[item.object], LibraryPlace::Bottom);
    Ok(())
}

/// A legendary creature, to sacrifice (CR 205.4a, 701.21).
fn legendary_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    filters::creature(q, asker, id) && q.chars(id).supertypes.legendary
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_creatures_and_graveyards),
    additional_cost: Some(Cost::sacrifice(1, legendary_creature)),
    ..oracle::ULTIMATE_NULLIFICATION
};
