use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Flamebreak deals 3 damage to each creature without flying and each player. Creatures dealt damage this way can't be
/// regenerated this turn" (CR 120.3, 701.19c): the creatures are those the damage events record, so one whose damage was prevented
/// can still be regenerated, and one the damage was redirected to can't. A creature with lethal damage is destroyed only once the
/// spell has resolved (CR 704.3), so it is barred in time.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    effects::damage_each_creature_where_and_each_player(g, item, 3, |g, id| !g.chars(id).keywords.has(Keyword::Flying));
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    instruction(g, |g| {
        for permanent in dealt {
            if g.chars(permanent).is(CardType::Creature) {
                g.add_effect(item.object, permanent, EffectKind::CantBeRegenerated, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FLAMEBREAK };
