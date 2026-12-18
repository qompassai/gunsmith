use ashpd::desktop::file_chooser::SelectedFiles;

pub async fn pick_file() -> Result<SelectedFiles, ashpd::Error> {
    let files = SelectedFiles::open_file()
        .title("Open a report")
        .accept_label("Open")
        .modal(true)
        .multiple(false)
        .send()
        .await?
        .response()?;
    Ok(files)
}
