use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Scry 3, then reveal the top card of your library. If it's a land or double-faced card, draw a card." (CR 701.22a, 701.20a,
/// 712.1): a double-faced card is a transforming or a modal one, whichever face it shows. An empty library reveals nothing.
fn scry_reveal_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::scry(g, item, 3)?;
    let Some(top) = g.state().library_top(you) else { return Ok(()) };
    g.reveal(you, &[top]);
    g.end_sentence();
    if g.chars(top).is(CardType::Land) || g.double_faced(top) {
        g.draw(you, 1);
    }
    Ok(())
}

/// "Other transformed permanents you control" (CR 701.27h): double-faced permanents with their back face up, however they came to
/// show it, a modal double-faced one included: the card's 2023-04-14 ruling, that those never are, is of the rules before modal
/// double-faced cards could transform (the 2025-09-19 rulings: "a change from previous rules"). A merged permanent is none.
fn other_transformed_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let permanent = q.state().obj(affected);
    permanent.transformed
        && q.state().merge_of(affected).is_none()
        && statics::other_permanents_you_control(q, source, affected, so_far)
}

fn have_trample_and_ward(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_trample(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

const WARD_2: AbilityDef =
    triggers::ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)");

/// Gargantuan Slabhorn: trample is the core's, from the JSON; its ward is its own ability and, as `delayed`, the one it grants.
pub static BACK: CardDef = CardDef {
    abilities: &[WARD_2],
    delayed: &[WARD_2],
    statics: &[static_ability(
        Layer::Ability,
        other_transformed_permanents_you_control,
        have_trample_and_ward,
        "Other transformed permanents you control have trample and ward {2}.",
    )],
    ..oracle::GARGANTUAN_SLABHORN
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        scry_reveal_draw,
        "When this Siege enters, scry 3, then reveal the top card of your library. If it's a land or double-faced card, draw a card.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_PYRULEA
};
