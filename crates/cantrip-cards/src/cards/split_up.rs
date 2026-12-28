use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all untapped creatures." (CR 701.8a, 608.2c): every creature untapped as the spell resolves, destroyed at once.
fn destroy_untapped(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.obj(id).tapped).collect();
    g.destroy_all(&doomed);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_all_tapped_creatures, "Destroy all tapped creatures."),
    mode(destroy_untapped, "Destroy all untapped creatures."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SPLIT_UP };
