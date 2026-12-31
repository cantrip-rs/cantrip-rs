use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "The number of opponents who control more lands than you": each opponent whose lands outnumber `you`'s counts once, an equal
/// count not at all. Counted as the ability resolves (CR 608.2h).
fn opponents_who_control_more_lands(q: &dyn Query, you: PlayerId) -> usize {
    let ours = lands_you_control(q, you);
    q.state().opponents(you).filter(|&opponent| lands_you_control(q, opponent) > ours).count()
}

/// "Create X 1/1 white Spirit creature tokens with flying, where X is the number of opponents who control more lands than you."
/// (CR 111.1, 608.2h): X of 0 makes no tokens.
fn create_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = opponents_who_control_more_lands(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_spirits,
        "At the beginning of your end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of opponents who control more lands than you.",
    )],
    ..oracle::PRIEST_OF_THE_BLESSED_GRAF
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
