use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Sophina, Spearsage Deserter attacks, investigate once for each nontoken attacking creature." (CR 508.4, 603.2,
/// 701.16a). The attacking creatures are counted as the ability resolves (CR 608.2h), whoever controls them, Sophina included
/// (she is still attacking then, CR 508.4). A token is no nontoken creature (CR 111.1), and a creature that has left combat is
/// no longer attacking, so it is not counted. Each investigation is one of its own (CR 701.16a), as Disorder in the Court's and
/// Carnage Interpreter's are. Partner—Friends forever is characteristics only (CR 702.124a), so it needs no ability here.
fn investigate_for_each_nontoken_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_attacking(id) && !g.obj(id).token).count();
    for _ in 0..count {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        investigate_for_each_nontoken_attacker,
        "Whenever Sophina, Spearsage Deserter attacks, investigate once for each nontoken attacking creature.",
    )],
    ..oracle::SOPHINA_SPEARSAGE_DESERTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
