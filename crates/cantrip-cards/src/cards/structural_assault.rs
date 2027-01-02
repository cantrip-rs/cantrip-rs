use cantrip_api::*;
use cantrip_mechanics::{effects, history::artifacts_put_into_graveyards_this_turn};
use cantrip_oracle as oracle;

/// "Destroy all artifacts, then Structural Assault deals damage to each creature equal to the number of artifacts that were put
/// into graveyards from the battlefield this turn." (CR 701.8, 608.2c): the artifacts are destroyed together, then counted, every
/// one that went to a graveyard this turn for any reason (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_of_type::<{ CardType::Artifact as u8 }>(g, item)?;
    g.end_sentence();
    let n = artifacts_put_into_graveyards_this_turn(g) as u32;
    effects::damage_each_creature(g, item, n);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::STRUCTURAL_ASSAULT };
