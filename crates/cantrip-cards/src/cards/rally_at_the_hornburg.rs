use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Human Soldier creature tokens. Humans you control gain haste until end of turn." (CR 111.1,
/// 611.2c): the two sentences are followed in order, so the tokens are among the Humans; "Human" is read through the
/// words of this text (CR 612.2) and the permanents are those you control as it resolves.
fn rally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_human_soldiers::<2>(g, item)?;
    g.end_sentence();
    let human = g.words(item.object).subtype(Subtype::Human);
    let humans: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(human)).collect();
    effects::each_gains_haste_until_end_of_turn(g, item, &humans);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], rally), ..oracle::RALLY_AT_THE_HORNBURG };

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
