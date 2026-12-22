use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, effects};
use cantrip_oracle as oracle;

/// "If it's night, it becomes day. Otherwise, it becomes night." (CR 732.1, 608.2c): one instruction, so the night it makes is not
/// asked about again. A game that is neither becomes night.
fn turn_day_or_night(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    if g.state().turn.day_night == DayNight::Night { g.become_day() } else { g.become_night() }
}

/// "You gain 1 life. You may draw a card. If you do, discard a card." (CR 119.3): the loot is the shared recipe, which discards
/// even when the draw was replaced (CR 118.12, the card's ruling).
fn gain_life_and_loot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 1)?;
    g.end_sentence();
    effects::may_draw_then_discard(g, item)
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{3}").and(TAP), turn_day_or_night, "{3}, {T}: If it's night, it becomes day. Otherwise, it becomes night. Activate only as a sorcery.").sorcery_speed(),
        triggered(
            DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
            gain_life_and_loot,
            "Whenever day becomes night or night becomes day, you gain 1 life. You may draw a card. If you do, discard a card.",
        ),
    ],
    ..oracle::THE_CELESTUS
};
