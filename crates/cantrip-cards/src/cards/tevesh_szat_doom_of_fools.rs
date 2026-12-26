use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 0/1 black Thrull creature tokens." (CR 111.1)
fn two_thrulls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::THRULL, 2)?;
    Ok(())
}

fn another_creature_or_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source && (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker)))
}

const ANOTHER_CREATURE_OR_PLANESWALKER: Selection =
    Selection::of(select::up_to(1), &[select::part(&(another_creature_or_planeswalker as SelectFn), 0, "")]).called("other creature or planeswalker");

/// "You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw another card if the sacrificed permanent was
/// a commander." (CR 608.2d, 903.3): being a commander is asked of the permanent as it was on the battlefield.
fn sacrifice_a_fool(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, ANOTHER_CREATURE_OR_PLANESWALKER)?;
    if sacrificed.is_empty() {
        return Ok(());
    }
    let was_a_commander = sacrificed.permanents().iter().any(|&id| g.obj(id).commander);
    effects::draw(g, item, 2)?;
    if was_a_commander {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// "Gain control of all commanders. Put all commanders from the command zone onto the battlefield under your control." (CR 903.3d,
/// 611.2a, 608.2c): every commander on the battlefield at once, with no end; then every player's commander in the command zone, together.
/// None of them is cast, so the commander tax does not grow (CR 903.8).
fn doom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).commander).collect();
    g.gain_control_of_all(item.object, &commanders, you, Duration::Indefinite);
    g.end_sentence();
    let waiting: Vec<(ObjectId, PlayerId)> =
        g.state().zone(Zone::COMMAND).iter().copied().filter(|&id| g.obj(id).commander).map(|id| (id, you)).collect();
    g.put_all_onto_battlefield(&waiting)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), two_thrulls, "+2: Create two 0/1 black Thrull creature tokens."),
        ability(
            loyalty(1),
            sacrifice_a_fool,
            "+1: You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw another card if the sacrificed permanent was a commander.",
        ),
        ability(
            loyalty(-10),
            doom,
            "\u{2212}10: Gain control of all commanders. Put all commanders from the command zone onto the battlefield under your control.",
        ),
    ],
    ..oracle::TEVESH_SZAT_DOOM_OF_FOOLS
};

pub static EXTRA: &[&CardDef] = &[&tokens::THRULL];
