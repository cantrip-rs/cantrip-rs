use cantrip_api::*;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_mechanics::{effects, sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "Whenever Thalia and The Gitrog Monster attacks, sacrifice a creature or land, then draw a card." (CR 701.21a, 121.1): its
/// controller chooses one creature or land they control to sacrifice, and draws whether or not anything was sacrificed, as
/// "then" makes the draw a separate instruction rather than one conditional on the sacrifice.
fn sacrifice_a_creature_or_land_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let eligible: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) || chars.is(CardType::Land)
        })
        .collect();
    sacrifice_one_of(g, player, item.object, 1, eligible)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        sacrifice_a_creature_or_land_then_draw,
        "Whenever Thalia and The Gitrog Monster attacks, sacrifice a creature or land, then draw a card.",
    )],
    // "You may play an additional land on each of your turns." (CR 305.2)
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    // "Creatures and nonbasic lands your opponents control enter tapped." (CR 614.1d)
    replacements: &[opponents_enter_tapped::<{ enter_tapped::CREATURES | enter_tapped::NONBASIC_LANDS }>("enters tapped")],
    ..oracle::THALIA_AND_THE_GITROG_MONSTER
};
