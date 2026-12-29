use cantrip_api::*;
use cantrip_oracle as oracle;

/// A colorless 2/2 Assembly-Worker artifact creature token (CR 111.4). Urza's Factory creates it.
pub static ASSEMBLY_WORKER: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    colors: Some(ColorSet::NONE),
    power: Some(2),
    toughness: Some(2),
    ..token!(AssemblyWorker)
};

/// "{7}, {T}: Create a 2/2 colorless Assembly-Worker artifact creature token." (CR 111.1): one under `item`'s controller,
/// made with the words of its source's text (CR 612).
fn create_assembly_worker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&ASSEMBLY_WORKER);
    g.create_tokens_worded(&[(token, item.controller)], false, None, g.words(item.object))?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&ASSEMBLY_WORKER];

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{7}").and(TAP), create_assembly_worker, "{7}, {T}: Create a 2/2 colorless Assembly-Worker artifact creature token."),
    ],
    ..oracle::URZAS_FACTORY
};
