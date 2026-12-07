#![windows_subsystem = "windows"]

use image::ImageFormat;
use rodio::{Decoder, OutputStream, Sink};
use serenity::async_trait;
use serenity::builder::{
    CreateAttachment, CreateCommand, CreateCommandOption, CreateInteractionResponse,
    CreateInteractionResponseFollowup, CreateInteractionResponseMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandOptionType, Interaction, ResolvedOption, ResolvedValue};
use serenity::model::gateway::Ready;
use serenity::model::id::{ChannelId, GuildId};
use serenity::prelude::*;
use std::io::Cursor;
use std::process::Command;
use std::os::windows::process::CommandExt;
use std::time::Duration;
use windows::core::BOOL;
use xcap::Monitor;
use std::ptr;

const SHUTDOWN_PRIVILEGE: u32 = 19;
const OPTION_SHUTDOWN: u32 = 6;
const STATUS_ASSERTION_FAILURE: i32 = 0xC0000420u32 as i32;

const MIJN_USER_ID: u64 = 677911783695974405; // Vervang door jouw numerieke Discord User ID
const DAAN_USER_ID: u64 = 854647644533424158; // Vervang door daan zijn Discord User ID
const TEST_GUILD_ID: u64 = 1453364114700369952; // Jouw Discord Server ID
const STATUS_CHANNEL_ID: u64 = 1575510972808953999; // Jouw Discord Channel ID
const UPDATE_REPO_OWNER: &str = "MattPlayGamez";
const UPDATE_REPO_NAME: &str = "project-raes";
const UPDATE_BIN_NAME: &str = "updateManager";
// const SOUND: &[u8] = include_bytes!("../temp.mp3");
const SOUND: &[u8] = include_bytes!("../sound1.mp3");

// Direct geluid afspelen bij /floep
pub fn floep() {
    let Ok((_stream, stream_handle)) = OutputStream::try_default() else {
        eprintln!("Geen audio-uitvoerapparaat gevonden");
        return;
    };

    let Ok(sink) = Sink::try_new(&stream_handle) else {
        eprintln!("Kon audio-sink niet aanmaken");
        return;
    };

    match Decoder::new(Cursor::new(SOUND)) {
        Ok(source) => {
            sink.set_volume(1.0); // set the volume to 1.0
            sink.append(source);
            sink.sleep_until_end();
        }
        Err(e) => eprintln!("Fout bij decoderen van sound1.mp3: {e}"),
    }
}

pub fn floep_url(url: &str) {
    let Ok((_stream, stream_handle)) = OutputStream::try_default() else {
        eprintln!("Geen audio-uitvoerapparaat gevonden");
        return;
    };

    let Ok(sink) = Sink::try_new(&stream_handle) else {
        eprintln!("Kon audio-sink niet aanmaken");
        return;
    };

    let response = match reqwest::blocking::get(url) {
        Ok(response) => response,
        Err(e) => {
            eprintln!("Kon geluid niet downloaden: {e}");
            return;
        }
    };

    if !response.status().is_success() {
        eprintln!("Server gaf HTTP-status terug: {}", response.status());
        return;
    }

    let audio_data = match response.bytes() {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("Kon audio niet ophalen: {e}");
            return;
        }
    };

    match Decoder::new(Cursor::new(audio_data)) {
        Ok(source) => {
            sink.set_volume(1.0);
            sink.append(source);
            sink.sleep_until_end();
        }
        Err(e) => eprintln!("Fout bij decoderen van audio: {e}"),
    }
}


// Screenshot maken bij /screenshot
pub fn maak_screenshot() -> Result<Vec<u8>, String> {
    let monitors = Monitor::all().map_err(|e| format!("Kan monitoren niet ophalen: {e}"))?;
    let primary = monitors
        .into_iter()
        .next()
        .ok_or_else(|| "Geen monitor gevonden".to_string())?;

    let img = primary
        .capture_image()
        .map_err(|e| format!("Screenshot mislukt: {e}"))?;

    let mut png_bytes = Vec::new();
    let mut cursor = Cursor::new(&mut png_bytes);
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|e| format!("PNG-conversie mislukt: {e}"))?;

    Ok(png_bytes)
}

// PowerShell uitvoeren bij /command
const CREATE_NO_WINDOW: u32 = 0x08000000;

async fn voer_powershell_uit(cmd: &str) -> String {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy", "Bypass",
            "-Command", cmd
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    match output {
        Ok(result) => {
            let stdout = String::from_utf8_lossy(&result.stdout);
            let stderr = String::from_utf8_lossy(&result.stderr);

            if !result.status.success() {
                format!("Error:\n{}", stderr)
            } else if !stderr.is_empty() {
                format!("{}\nWarnings:\n{}", stdout, stderr)
            } else {
                stdout.to_string()
            }
        }
        Err(e) => format!("Failed to execute PowerShell: {}", e),
    }
}

// Pc afsluiten bij /shutdown
pub fn sluit_pc_af() -> Result<(), String> {
    Command::new("shutdown")
        .args(["/s", "/t", "5", "/f"])
        .output()
        .map(|_| ())
        .map_err(|e| format!("Kon shutdown niet starten: {e}"))
}

// Displays a fullscreen BSOD simulation using hidden PowerShell.
#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlAdjustPrivilege(
        privilege: u32,
        enable: u8,
        client: u8,
        enabled: *mut u8,
    ) -> i32;

    fn NtRaiseHardError(
        error_status: i32,
        number_of_parameters: u32,
        unicode_string_parameter_mask: usize,
        parameters: *mut usize,
        valid_response_options: u32,
        response: *mut u32,
    ) -> i32;
}
fn start_bsod() {
    const TRUE: u8 = 1;
    const FALSE: u8 = 0;

    let mut enabled: u8 = FALSE;
    unsafe {
        RtlAdjustPrivilege(SHUTDOWN_PRIVILEGE, TRUE, FALSE, &mut enabled);
    }

    if enabled == 0 {
        let mut response: u32 = 0;
        unsafe {
            NtRaiseHardError(
                STATUS_ASSERTION_FAILURE,
                0,
                0,
                ptr::null_mut(),
                OPTION_SHUTDOWN,
                &mut response,
            );
        }
    }
}


// pub fn start_bsod() -> Result<(), String> {
//     let script = r#"
// Add-Type -AssemblyName System.Windows.Forms
// Add-Type -AssemblyName System.Drawing
//
// [System.Windows.Forms.Application]::EnableVisualStyles()
//
// $form = New-Object System.Windows.Forms.Form
// $form.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::None
// $form.WindowState = [System.Windows.Forms.FormWindowState]::Maximized
// $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen
// $form.BackColor = [System.Drawing.Color]::FromArgb(0, 120, 215)
// $form.TopMost = $true
// $form.KeyPreview = $true
//
// $face = New-Object System.Windows.Forms.Label
// $face.Text = ':('
// $face.ForeColor = [System.Drawing.Color]::White
// $face.Font = New-Object System.Drawing.Font('Segoe UI Light', 90)
// $face.AutoSize = $true
// $face.Location = New-Object System.Drawing.Point(150, 70)
// $form.Controls.Add($face)
//
// $title = New-Object System.Windows.Forms.Label
// $title.Text = 'Your device ran into a problem and needs to restart.'
// $title.ForeColor = [System.Drawing.Color]::White
// $title.Font = New-Object System.Drawing.Font('Segoe UI Light', 25)
// $title.AutoSize = $true
// $title.Location = New-Object System.Drawing.Point(160, 280)
// $form.Controls.Add($title)
//
// $description = New-Object System.Windows.Forms.Label
// $description.Text = "This is a simulated blue screen.`nNo system crash has occurred."
// $description.ForeColor = [System.Drawing.Color]::White
// $description.Font = New-Object System.Drawing.Font('Segoe UI', 14)
// $description.AutoSize = $true
// $description.Location = New-Object System.Drawing.Point(160, 370)
// $form.Controls.Add($description)
//
// $exitText = New-Object System.Windows.Forms.Label
// $exitText.Text = 'Press ESC or ALT + F4 to close this simulation.'
// $exitText.ForeColor = [System.Drawing.Color]::White
// $exitText.Font = New-Object System.Drawing.Font('Segoe UI', 11)
// $exitText.AutoSize = $true
// $exitText.Location = New-Object System.Drawing.Point(160, 470)
// $form.Controls.Add($exitText)
//
// $form.Add_KeyDown({
//     param($sender, $eventArgs)
//
//     if ($eventArgs.KeyCode -eq [System.Windows.Forms.Keys]::Escape) {
//         $sender.Close()
//     }
// })
//
// [System.Windows.Forms.Application]::Run($form)
// "#;
//
//     Command::new("powershell.exe")
//         .args([
//             "-NoLogo",
//             "-NoProfile",
//             "-ExecutionPolicy",
//             "Bypass",
//             "-WindowStyle",
//             "Hidden",
//             "-STA",
//             "-Command",
//             script,
//         ])
//         .creation_flags(CREATE_NO_WINDOW)
//         .spawn()
//         .map(|_| ())
//         .map_err(|e| format!("Failed to start BSOD simulation: {e}"))
// }

fn check_update_from_github() -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("Project-RAES-Updater")
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let api_url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        UPDATE_REPO_OWNER,
        UPDATE_REPO_NAME
    );

    let response = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("GitHub connection failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("GitHub API error: {e}"))?;

    let body = response
        .text()
        .map_err(|e| format!("Failed reading GitHub response: {e}"))?;

    let release: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid GitHub response: {e}"))?;

    let version = release["tag_name"]
        .as_str()
        .ok_or("Release tag not found")?;

    let release_url = release["html_url"]
        .as_str()
        .ok_or("Release URL not found")?;

    let asset_name = format!("{}.exe", UPDATE_BIN_NAME);

    let assets = release["assets"]
        .as_array()
        .ok_or("Release assets not found")?;

    let asset = assets
        .iter()
        .find(|asset| {
            asset["name"].as_str() == Some(asset_name.as_str())
        })
        .ok_or_else(|| {
            format!("Latest release {version} does not contain {asset_name}")
        })?;

    let download_url = asset["browser_download_url"]
        .as_str()
        .ok_or("Download URL not found")?;

    let expected_prefix = format!(
        "https://github.com/{}/{}/releases/download/",
        UPDATE_REPO_OWNER,
        UPDATE_REPO_NAME
    );

    if !download_url.starts_with(&expected_prefix) {
        return Err("Unexpected download URL".to_string());
    }

    let digest = asset["digest"]
        .as_str()
        .unwrap_or("Not provided by GitHub");

    let size = asset["size"]
        .as_u64()
        .unwrap_or(0);

    Ok(format!(
        "**Latest updateManager release: {}**\n\
         Asset: `{}`\n\
         Size: {} bytes\n\
         SHA-256: `{}`\n\
         Release: {}\n\
         Download: {}",
        version,
        asset_name,
        size,
        digest,
        release_url,
        download_url
    ))
}

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Ingelogd als {}", ready.user.name);

        let guild_id = GuildId::new(TEST_GUILD_ID);
        let commands = vec![
            CreateCommand::new("floep").description("Speelt sound1.mp3 af"),
            CreateCommand::new("update").description("Downloads and installs the latest GitHub update"),
            CreateCommand::new("floepcustom")
                .description("Speelt een geluid af van een website (https://example.org/sound.wav)")
                .add_option(
                    CreateCommandOption::new(
                        CommandOptionType::String,
                        "url",
                        "De URL naar het audio bestand, eindigend in .mp3 of .wav"
                    )
                        .required(true),
                ),
            CreateCommand::new("screenshot").description("Maakt een screenshot van je pc"),
            CreateCommand::new("command")
                .description("Voert een PowerShell-commando uit op je pc")
                .add_option(
                    CreateCommandOption::new(
                        CommandOptionType::String,
                        "cmd",
                        "Het PowerShell-commando om uit te voeren",
                    )
                        .required(true),
                ),
            CreateCommand::new("shutdown").description("Sluit je pc af over 5 seconden"),
            CreateCommand::new("bsod").description("Displays a fullscreen BSOD simulation"),
        ];

        if let Err(e) = guild_id.set_commands(&ctx.http, commands).await {
            eprintln!("Kon commands niet registreren: {e}");
        }

        let channel_id = ChannelId::new(STATUS_CHANNEL_ID);
        let _ = channel_id
            .say(&ctx.http, format!("Bot online als **{}**.", ready.user.name))
            .await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };

        const ALLOWED_USER_IDS: &[u64] = &[
            MIJN_USER_ID,
            DAAN_USER_ID,
        ];

        if !ALLOWED_USER_IDS.contains(&command.user.id.get()) {
            let msg = CreateInteractionResponseMessage::new()
                .content("Geen toegang.")
                .ephemeral(true);

            let _ = command
                .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                .await;

            return;
        }

        match command.data.name.as_str() {
            "floep" => {
                tokio::task::spawn_blocking(floep);
                let msg = CreateInteractionResponseMessage::new().content("Floep afgespeeld!");
                let _ = command
                    .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                    .await;
            }

            "floepcustom" => {
                let url = command.data.options.iter()
                    .find(|option| option.name == "url")
                    .and_then(|option| {
                        match &option.value {
                            serenity::all::CommandDataOptionValue::String(url) => Some(url.clone()),
                            _ => None,
                        }
                    });

                if let Some(url) = url {
                    tokio::task::spawn_blocking(move || {
                        floep_url(&url);
                    });

                    let msg = CreateInteractionResponseMessage::new()
                        .content("Custom geluid wordt afgespeeld!");

                    let _ = command
                        .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                        .await;
                } else {
                    let msg = CreateInteractionResponseMessage::new()
                        .content("Geen geldige URL opgegeven!");

                    let _ = command
                        .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                        .await;
                }
            }

            "update" => {
                let _ = command.defer(&ctx.http).await;

                let result = tokio::task::spawn_blocking(
                    check_update_from_github
                ).await;

                let message = match result {
                    Ok(Ok(info)) => info,

                    Ok(Err(error)) => {
                        format!("Update check failed: {error}")
                    }

                    Err(error) => {
                        format!("Update task failed: {error}")
                    }
                };

                let _ = command.edit_response(
                    &ctx.http,
                    EditInteractionResponse::new()
                        .content(message),
                ).await;
            }
            "screenshot" => {
                let _ = command.defer(&ctx.http).await;

                let res = tokio::task::spawn_blocking(maak_screenshot).await;
                match res {
                    Ok(Ok(bytes)) => {
                        let attachment = CreateAttachment::bytes(bytes, "screenshot.png");
                        let followup = CreateInteractionResponseFollowup::new()
                            .content("Screenshot van je pc:")
                            .add_file(attachment);
                        let _ = command.create_followup(&ctx.http, followup).await;
                    }
                    Ok(Err(err)) => {
                        let _ = command
                            .edit_response(
                                &ctx.http,
                                EditInteractionResponse::new().content(err),
                            )
                            .await;
                    }
                    Err(e) => {
                        let _ = command
                            .edit_response(
                                &ctx.http,
                                EditInteractionResponse::new().content(format!("Thread-fout: {e}")),
                            )
                            .await;
                    }
                }
            }

            "command" => {
                let _ = command.defer(&ctx.http).await;

                let ps_cmd = command
                    .data
                    .options()
                    .into_iter()
                    .find_map(|opt| match opt {
                        ResolvedOption {
                            name: "cmd",
                            value: ResolvedValue::String(s),
                            ..
                        } => Some(s),
                        _ => None,
                    })
                    .unwrap_or("");

                let output = voer_powershell_uit(ps_cmd).await;
                let antwoord = format!("```powershell\n{output}\n```");

                let _ = command
                    .edit_response(
                        &ctx.http,
                        EditInteractionResponse::new().content(antwoord),
                    )
                    .await;
            }

            "shutdown" => {
                let res = sluit_pc_af();
                let tekst = match res {
                    Ok(()) => "Pc wordt over 5 seconden afgesloten (`shutdown /a` om te annuleren).",
                    Err(ref e) => e.as_str(),
                };
                let msg = CreateInteractionResponseMessage::new().content(tekst);
                let _ = command
                    .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                    .await;
            }
            "bsod" => {
                start_bsod();
                let response = "BSOD simulation started. Press ESC to close it.";

                let msg = CreateInteractionResponseMessage::new()
                    .content(response)
                    .ephemeral(true);

                let _ = command
                    .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
                    .await;
            }

            _ => {}
        }
    }
}

async fn discord_log(ctx: &Context, message: impl AsRef<str>) {
    let channel = ChannelId::new(STATUS_CHANNEL_ID);

    if let Err(error) = channel.say(&ctx.http, message.as_ref()).await {
        eprintln!("Discord logging failed: {error}");
    }
}

#[tokio::main]
async fn main() {
    let token = env!("DISCORD_TOKEN");

    let mut client = Client::builder(&token, GatewayIntents::empty())
        .event_handler(Handler)
        .await
        .expect("Fout bij aanmaken van Discord-client");

    if let Err(why) = client.start().await {
        eprintln!("Client fout: {why:?}");
    }
}
