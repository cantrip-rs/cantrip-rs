use cantrip_api::*;
use cantrip_mechanics::{effects, pump};
use cantrip_oracle as oracle;

/// "Until end of turn, other Elves you control gain vigilance and get +1/+1 for each +1/+1 counter on Haldir." (CR 611.2c, 613.1f,
/// 613.4c): the Elves are the permanents its controller controls as it resolves, creatures or not, and none that comes later. The
/// counters are counted then too, those Haldir last had if he has left the battlefield (CR 608.2h).
fn other_elves_gain_vigilance_and_get_plus_one_per_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::PlusOne);
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).has_subtype(elf))
        .collect();
    g.one_instruction(&mut |g| {
        for &other in &elves {
            effects::gain_until_end_of_turn(g, item.object, other, Keyword::Vigilance);
            pump(g, item.object, other, n, n);
        }
        Ok(())
    })
}

/// "Haldir enters with X +1/+1 counters on it." (CR 614.1c, 107.3m)
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{5}{G}"),
        other_elves_gain_vigilance_and_get_plus_one_per_counter,
        "{5}{G}: Until end of turn, other Elves you control gain vigilance and get +1/+1 for each +1/+1 counter on Haldir.",
    )],
    ..oracle::HALDIR_L_RIEN_LIEUTENANT
};
