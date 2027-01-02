use cantrip_api::*;
use cantrip_mechanics::{choose, effects, tokens};
use cantrip_oracle as oracle;

/// "Roll two d6 and choose one result. Destroy each creature with power greater than or equal to that result. Then create a number of
/// 2/2 white Knight creature tokens with vigilance equal to the other result." (CR 706.2, 608.2c, 701.8a): the results are those after
/// every modifier, and two equal ones leave nothing to choose. Every creature of that power goes at once, whoever controls it, before
/// there is a Knight. A result below 0 makes no Knights (CR 107.1b).
fn destroy_by_one_result_and_make_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some([result, other]) = choose::one_result_of_two_dice(g, item, 6)? else { return Ok(()) };
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).power.is_some_and(|power| power >= result)).collect();
    g.destroy_all(&doomed);
    tokens::create(g, item.controller, &tokens::KNIGHT, other.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_by_one_result_and_make_the_other), ..oracle::VALIANT_ENDEAVOR };

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
