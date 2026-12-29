use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all [permanents of a type]." (CR 406.2, 608.2c): every one on the battlefield, whoever controls it, in one move.
fn exile_all_of(g: &mut dyn Game, kind: CardType) {
    let all: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(kind)).collect();
    g.exile_all(&all);
}

/// "Exile all artifacts."
fn exile_artifacts(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    exile_all_of(g, CardType::Artifact);
    Ok(())
}

/// "Exile all creatures."
fn exile_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_creatures(g);
    Ok(())
}

/// "Exile all enchantments."
fn exile_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    exile_all_of(g, CardType::Enchantment);
    Ok(())
}

/// "Exile all planeswalkers."
fn exile_planeswalkers(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    exile_all_of(g, CardType::Planeswalker);
    Ok(())
}

/// "Choose one —" (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(exile_artifacts, "Exile all artifacts."),
    mode(exile_creatures, "Exile all creatures."),
    mode(exile_enchantments, "Exile all enchantments."),
    mode(exile_planeswalkers, "Exile all planeswalkers."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MERCILESS_EVICTION };
