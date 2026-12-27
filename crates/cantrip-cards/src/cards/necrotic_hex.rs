use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Each player sacrifices six creatures of their choice. You create six tapped 2/2 black Zombie creature tokens." (CR 701.21a,
/// 101.4, 111.1): every choice is made in turn order, the sacrifices happen at once, and then the six Zombies enter together,
/// however many creatures were sacrificed.
fn sacrifice_six_then_six_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_sacrifices_creatures::<6>(g, item)?;
    g.end_sentence();
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 6)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_six_then_six_zombies), ..oracle::NECROTIC_HEX };

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
