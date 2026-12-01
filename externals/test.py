import logging
import os
import subprocess
import sys

SCRIPT_NAME = __file__.replace(".py", "")
SUCCEEDED_PATH = "./files/succeeded/"
FAILED_PATH = "./files/failed/"

logging.basicConfig(
    filename=f"{SCRIPT_NAME}.log",
    encoding="utf-8",
    filemode="a",
    format="{asctime} - {levelname}: {message}",
    style="{",
    datefmt="%Y-%m-%d %H:%M:%S",
    level=logging.DEBUG)

def main():
    logging.debug("Starting script.")
    
    file = None
    try:
        file = sys.argv[1]
    except Exception as e:
        message = "Missing file argument."
        logging.error(message)
        print(message, file=sys.stderr)
        sys.exit(1)

    logging.info(f"Start processing file: {file}.")

    file_elements = file.split(os.sep)
    path = file_elements[:-1]
    file_name = file_elements[-1]
     
    try:
        # add processing here
        subprocess.run(f"mv {file} {SUCCEEDED_PATH}{os.sep}{file_name}", shell=True)
    except Exception as e:
        subprocess.run(f"mv {file} {FAILED_PATH}{os.sep}{file_name}", shell=True)
        message = f"An error occurred while processing file {file}: {e}"
        logging.error(message)
        print(message, file=sys.stderr)
        sys.exit(1)

    message = f"Processed file '{file}' successfully."
    logging.info(message)
    print(message, file=sys.stdout)
    sys.exit(0)

if __name__ == "__main__":
    main()
