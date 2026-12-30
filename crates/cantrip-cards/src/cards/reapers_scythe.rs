use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::job_select::JOB_SELECT;
use cantrip_mechanics::statics::{also_a, plus_pt_per_counter_on_this};
use cantrip_mechanics::{history, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a soul counter on this Equipment for each player who lost life this turn." (CR 119.3, 122.1, 800.4i): each player once, however
/// much they lost or gained, you among them, and one who has left the game since.
fn a_soul_for_each_player_who_lost_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players = std::iter::once(you).chain(g.state().opponents_ever(you)).filter(|&player| history::lost_life_this_turn(g, player)).count();
    g.add_counters(item.object, CounterKind::Soul, players as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        JOB_SELECT,
        triggered(
            triggers::YOUR_END_STEP,
            a_soul_for_each_player_who_lost_life,
            "At the beginning of your end step, put a soul counter on this Equipment for each player who lost life this turn.",
        ),
        equip(mana("{2}"), "Death Sickle \u{2014} Equip {2}"),
    ],
    statics: &[
        static_ability(
            Layer::Type,
            attached_object,
            also_a::<{ lands::sub(Subtype::Assassin) }>,
            "Equipped creature gets +1/+1 for each soul counter on this Equipment and is an Assassin in addition to its other types.",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_pt_per_counter_on_this::<{ CounterKind::Soul as usize }, 1, 1>,
            "Equipped creature gets +1/+1 for each soul counter on this Equipment and is an Assassin in addition to its other types.",
        )
        .continues(),
    ],
    ..oracle::REAPERS_SCYTHE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HERO_1_1_COLORLESS];
