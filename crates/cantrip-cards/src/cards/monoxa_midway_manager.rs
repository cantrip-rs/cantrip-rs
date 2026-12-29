use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you roll a 3 or higher" (CR 706.2, 603.2): a die its controller rolls, of any sides, whose result after every
/// modifier is 3 or more; the result is the trigger's `data`.
fn you_roll_3_or_higher(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_roll_a_die_with_its_result(q, me, event).filter(|fired| fired.data[0] as i32 >= 3)
}

/// "Monoxa gains first strike until end of turn. If the roll was 4 or higher, it gains menace until end of turn. If the roll was
/// 5 or higher, it gains lifelink until end of turn." (CR 702.7, 702.111, 702.15, 611.2a): three sentences, so three effects.
fn gain_keywords_for_the_roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = item.data[0] as i32;
    effects::this_gains_first_strike(g, item)?;
    g.end_sentence();
    if result >= 4 {
        effects::this_gains_until_end_of_turn(g, item, Keyword::Menace)?;
    }
    g.end_sentence();
    if result >= 5 {
        effects::this_gains_until_end_of_turn(g, item, Keyword::Lifelink)?;
    }
    Ok(())
}

/// "Roll a six-sided die." (CR 706.1a): the roll has no effect of its own.
fn roll_a_six_sided_die(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.roll_die(item.controller, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DIE_ROLLED, you_roll_3_or_higher),
            gain_keywords_for_the_roll,
            "Whenever you roll a 3 or higher, Monoxa gains first strike until end of turn. If the roll was 4 or higher, it gains menace until end of turn. If the roll was 5 or higher, it gains lifelink until end of turn.",
        ),
        ability(cost("{6}"), roll_a_six_sided_die, "{6}: Roll a six-sided die."),
    ],
    ..oracle::MONOXA_MIDWAY_MANAGER
};
