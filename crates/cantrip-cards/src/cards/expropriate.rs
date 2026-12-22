use cantrip_api::*;
use cantrip_mechanics::{choose, select, vote};
use cantrip_oracle as oracle;

/// "For each time vote, take an extra turn after this one. For each money vote, choose a permanent owned by the voter and gain
/// control of it. Exile Expropriate." The permanents are not targets, may be controlled by anyone and are the caster's to keep;
/// a voter who owns no permanent loses none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let [time, money] = vote::for_options::<2>(g, item, &CARD)?;
    g.add_extra_turns(you, count_u32(time.len()));
    g.end_sentence();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for voter in money {
        let owned: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).owner == voter).collect();
        chosen.extend(choose::select(g, you, item.object, Purpose::Choose, owned, select::cards(select::exactly(1)))?);
    }
    g.gain_control_of_all(item.object, &chosen, you, Duration::Indefinite);
    g.end_sentence();
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["time", "money"], ..oracle::EXPROPRIATE };
