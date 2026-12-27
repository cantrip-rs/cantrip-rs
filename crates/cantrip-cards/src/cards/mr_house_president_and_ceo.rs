use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

fn you_roll_a_4_or_higher(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_roll_a_die_with_its_result(q, me, event).filter(|fired| fired.data[0] >= 4)
}

/// "Create a 3/3 colorless Robot artifact creature token. If you rolled 6 or higher, instead create that token and a Treasure token."
/// (CR 614.6): the result after every modifier (CR 706.2), and the two tokens are created together.
fn create_a_robot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let mut made = vec![(g.card_id(&tokens::ROBOT_3_3), item.controller)];
    if item.data[0] >= 6 {
        made.push((g.card_id(&tokens::TREASURE), item.controller));
    }
    g.create_tokens_worded(&made, false, None, words)?;
    Ok(())
}

/// "Roll a six-sided die plus an additional six-sided die for each mana from Treasures spent to activate this ability." (CR 706.1a,
/// 601.2h by way of 602.2b): all the dice are rolled at once. Nothing was spent on a copy of the ability (CR 707.10).
fn roll_dice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let extra = history::activated_at(g, item).map_or(0, |end| history::mana_from_spent_activating(g, end, item.object, SourceKind::Treasure));
    g.roll_die_each(&vec![item.controller; 1 + extra as usize], 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DIE_ROLLED, you_roll_a_4_or_higher),
            create_a_robot,
            "Whenever you roll a 4 or higher, create a 3/3 colorless Robot artifact creature token. If you rolled 6 or higher, instead create that token and a Treasure token.",
        ),
        ability(cost("{4}, {T}"), roll_dice, "{4}, {T}: Roll a six-sided die plus an additional six-sided die for each mana from Treasures spent to activate this ability."),
    ],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::MR_HOUSE_PRESIDENT_AND_CEO
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_3_3, &tokens::TREASURE];
