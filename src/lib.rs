use eyre::WrapErr;
use slurm_spank::{
    spank_log_user, Context, Plugin, SpankHandle, SpankOption, SLURM_VERSION_NUMBER, SPANK_PLUGIN,
};

use std::error::Error;
use tracing::info;

// Required by the SPANK spec
SPANK_PLUGIN!(b"CATS", SLURM_VERSION_NUMBER, Cats);

#[derive(Default)]
struct Cats {
    greet: Option<String>,
}

unsafe impl Plugin for Cats {
    fn init(&mut self, spank: &mut SpankHandle) -> Result<(), Box<dyn Error>> {
        match spank.context()? {
            Context::Local | Context::Remote => {
                spank
                    .register_option(
                        SpankOption::new("greet")
                            .takes_value("name")
                            .usage("Greet [name] before running tasks"),
                    )
                    .wrap_err("Failed to register greet option")?;
            }
            _ => {}
        }
        return Ok(())
    }

    fn init_post_opt(&mut self, spank: &mut SpankHandle) -> Result<(), Box<dyn Error>> {
        self.greet = spank
            .get_option_value("greet")
            .wrap_err("Failed to read --greet option")?
            .map(|s| s.to_string());
        if let Some(name) = &self.greet {
            info!("User opted to greet {name}");
        }
        return Ok(())
    }

    fn local_user_init(&mut self, _spank: &mut SpankHandle) -> Result<(), Box<dyn Error>> {
        if let Some(name) = &self.greet {
            spank_log_user!("Hello {name} from CATS!");
        }
        return Ok(())
    }
}
