use cantrip_api::*;
use cantrip_mechanics::{clash, effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 green Elf Warrior creature tokens. Clash with an opponent. If you win, those creatures gain deathtouch until end
/// of turn" (CR 111.1, 611.2a, 701.30): the tokens are made first, and only those two get deathtouch.
fn make_elves_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elves = tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 2)?;
    if clash::with_an_opponent(g, item)?.won {
        instruction(g, |g| {
            for elf in elves {
                effects::gain_until_end_of_turn(g, item.object, elf, Keyword::Deathtouch);
            }
        });
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];

pub static CARD: CardDef = CardDef { spell: spell(&[], make_elves_and_clash), ..oracle::GILT_LEAF_AMBUSH };
